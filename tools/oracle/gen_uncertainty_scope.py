"""Generate the uncertainty inventory and 50-digit seam calculations from local formulas.

Run: python3 tools/oracle/gen_uncertainty_scope.py. No library calls are made.
"""

import re
import runpy
from collections.abc import Callable
from pathlib import Path
from typing import Any

import mpmath as mp

ROOT = Path(__file__).resolve().parents[2]
# mpmath constructs its numeric types dynamically; callbacks keep those values intact.
MPFloat = Any
ScalarFunction = Callable[[MPFloat], MPFloat]
SeamRecorder = Callable[[str, MPFloat, ScalarFunction, ScalarFunction], None]


def inventory() -> list[tuple[str, str, str, str]]:
    """List public free functions with their source signature and line."""
    return [
        (p.stem, m[1], m[0], str(text[: m.start()].count("\n") + 1))
        for p in sorted((ROOT / "src").glob("*.rs"))
        for text in (p.read_text(),)
        for m in re.finditer(r"^pub fn (\w+)[^{]+", text, re.MULTILINE)
    ]


def details(name: str, module: str) -> tuple[str, str]:
    """Give source-derived domain restrictions and seam families for each function."""
    if module == "batch":
        return "", ""
    if name.endswith(("_u", "_propagate")):
        base = name.removesuffix("_u").removesuffix("_propagate")
        domain, seams = details(base, module)
        return domain + "; std_dev finite and >= 0; correlations symmetric PSD, diagonal 1", seams
    domains = {
        "euler_load": ("e,i,l_eff > 0", "Smooth; no interior seam."),
        "euler_stress": ("e,slenderness > 0", "Smooth; no interior seam."),
        "euler_slenderness": ("e,stress > 0", "Smooth; no interior seam."),
        "stepped_column_factor": (
            "e,i1,l1,n1,i2,l2,n2 > 0",
            (
                "Minimum of segment pole bounds changes at equal bounds; unique "
                "lowest root remains smooth (S0)."
            ),
        ),
        "euler_load_foundation": (
            "e,i,l > 0; k_f >= 0",
            ("k_f=0 endpoint; floor(m_star) and max(1) candidate switches (S0); mode crossings F."),
        ),
        "johnson_transition": (
            "yield_stress,e > 0",
            (
                "Finite/overflow fallback to reordered square roots (S0); threshold "
                "depends on float type."
            ),
        ),
        "johnson_stress": (
            "yield_stress,e > 0; slenderness >= 0",
            "Parabola/Euler at lambda_t=pi sqrt(2e/yield_stress), J.",
        ),
        "rankine_stress": (
            "yield_stress,e > 0; slenderness >= 0",
            "Smooth; zero is a domain endpoint.",
        ),
        "tangent_modulus": (
            "e,sigma_02 > 0; n > 1; sigma >= 0",
            "sigma=0 branch, T; power evaluated in f64.",
        ),
        "tangent_modulus_stress": (
            "e,sigma_02,slenderness > 0; n > 1",
            "Minimum of two upper bounds changes; solved root remains smooth (S0).",
        ),
        "k_braced": ("ga,gb > 0", "No interior seam; bisection root on [pi,2pi]."),
        "k_sway": (
            "ga,gb > 0",
            "sin(x)/x limit at search endpoint x=0; no interior seam.",
        ),
        "g_for_k_braced": (
            "0.5 < k < 1; gb > 0; computed ga finite and > 0",
            "No interior formula seam; nonpositive/overflow ga is an error boundary.",
        ),
        "g_for_k_sway": (
            "k > 1; gb > 0; computed ga finite and > 0",
            "No interior formula seam; pole/nonpositive ga is an error boundary.",
        ),
        "stability_functions": (
            "0 <= p < 4",
            "p=0 limit; series/direct at p=1/pi² and 4/pi², A.",
        ),
        "torsional_load": ("e,g,j,l_z,r0 > 0; cw >= 0", "Smooth; cw=0 endpoint."),
        "flexural_torsional_symmetric": (
            "py,pz > 0; 0 < h <= 1",
            "At h=1 result=min(py,pz); repeated-root seam R at py=pz.",
        ),
        "flexural_torsional_load": (
            "px,py,pz,r0 > 0; x0,y0 real; x0²+y0² < r0²",
            (
                "Scaling minimum changes when two loads match (S0); decoupled lowest "
                "eigenvalue crossings R."
            ),
        ),
        "ltb_moment": ("e,g,iy,j,l,k,kw > 0; cw >= 0", "Smooth; cw=0 endpoint."),
        "ltb_length": ("e,g,iy,j,m > 0; cw >= 0", "Smooth; cw=0 endpoint."),
        "ltb_moment_monosymmetric": (
            "e,g,iy,j,l > 0; cw >= 0; beta_x real",
            "Rationalized formula at beta_x=0, L.",
        ),
        "plate_k_compression": (
            "alpha > 0",
            "floor(alpha), max(1) candidate switches S0; mode crossings P.",
        ),
        "plate_k_biaxial": (
            "alpha > 0; phi <= 2; at least one candidate has (m/alpha)²+phi > 0",
            (
                "max(1-2phi,0) at phi=0.5 and floor of its scaled root (S0); invalid "
                "candidate denominator at zero; selected mode crossings B."
            ),
        ),
        "plate_critical_stress": (
            "k,e,t,b > 0; -1 < nu <= 0.5",
            "Smooth; no interior seam.",
        ),
        "plate_k_compression_clamped": (
            "alpha > 0; floor(alpha/0.6)+1 < 2/epsilon(T)",
            (
                "floor(alpha/0.7), floor(alpha/0.6)+1, max(1), search window 256 (S0 "
                "if minimizer retained); mode crossings C; larger modes return "
                "NotConverged."
            ),
        ),
        "plate_k_compression_free_edge": (
            "alpha > 0; 0 <= nu <= 0.5; root must be bracketed by the 64-step search",
            (
                "Search cells in k from alpha^-2 to (alpha+alpha^-1)²; residual clamp"
                " sq-q²=0 is below searched cells. Cell sign and exact-zero branches "
                "S0 on a fixed root; root loss gives an error, not a finite jump."
            ),
        ),
    }
    if name in domains:
        return domains[name]
    if module == "secant":
        inverse = "yield" in name
        unequal = "unequal" in name
        domain = (
            "yield_stress > 0" if inverse else "0 <= sigma < pi²e/slenderness²"
        ) + "; e,slenderness > 0; "
        domain += (
            "ecc_b >= 0; abs(ecc_a) <= ecc_b" if unequal else ("ecc > 0" if inverse else "ecc >= 0")
        )
        seam = "Minimum root bound at yield_stress=Euler stress (S0); " if inverse else ""
        seam += (
            (
                "equal ends, ecc_b=0, ecc_a=-ecc_b limits; beta=cos(2u) interior/end "
                "maximum, E; inverse follows the same surface."
            )
            if unequal
            else "No interior seam; the inverse endpoint fallback is S0."
        )
        return domain, seam
    fixed = "fixed" in name
    domain = "0 <= p < " + ("4" if fixed else "1")
    if name == "amplification_end_moments":
        return (
            domain + "; -1 <= beta <= 1",
            "beta=cos(pi sqrt(p)) maximum switch E; p=0 endpoint.",
        )
    if "deflection" in name:
        seam = (
            "Series/direct at p="
            + ("16/pi²" if fixed else "4/pi²")
            + ", D; series termination when sum stops changing."
        )
    elif "uniform" in name and fixed:
        seam = "p=0 limit; series/direct at p=4/pi², U; series termination when sum stops changing."
    else:
        seam = "p=0 removable limit Z; no interior seam."
    return domain, seam


def seam_rows() -> list[str]:
    """Compute representative one-sided slopes in exact real arithmetic at 50 digits."""
    rows = []

    def add(label: str, x: MPFloat, left: ScalarFunction, right: ScalarFunction) -> None:
        step = right(x) - left(x)
        rows.append(
            f"| {label} | {mp.nstr(x, 14)} | {mp.nstr(step, 9)} | "
            f"{mp.nstr(mp.diff(left, x), 12)} | {mp.nstr(mp.diff(right, x), 12)} | "
            f"{'corner' if abs(step) <= mp.mpf('0.0001') else 'jump'} |"
        )

    sy, e = mp.mpf(250), mp.mpf(200000)
    transition = mp.pi * mp.sqrt(2 * e / sy)
    add(
        "J: lambda, e=200000, sy=250",
        transition,
        lambda v: sy * (1 - v * v / (2 * transition**2)),
        lambda v: mp.pi**2 * e / v**2,
    )
    add(
        "E: beta, p=0.25 (also unequal secant amplification)",
        mp.mpf(0),
        lambda _v: mp.mpf(1),
        lambda v: mp.sqrt((1 - v) ** 2 + 2 * v),
    )
    add(
        "L: beta_x; py=c=1",
        mp.mpf(0),
        lambda v: 1 / (mp.sqrt(v * v / 4 + 1) - v / 2),
        lambda v: v / 2 + mp.sqrt(v * v / 4 + 1),
    )
    add("R: py, uncoupled pz=1", mp.mpf(1), lambda v: v, lambda _v: mp.mpf(1))
    add(
        "P: alpha, modes 1 and 2",
        mp.sqrt(2),
        lambda v: (1 / v + v) ** 2,
        lambda v: (2 / v + v / 2) ** 2,
    )
    add(
        "F: k_f; e=i=l=1, modes 1 and 2",
        4 * mp.pi**4,
        lambda v: mp.pi**2 + v / mp.pi**2,
        lambda v: 4 * mp.pi**2 + v / (4 * mp.pi**2),
    )
    phi = mp.mpf("0.2")
    alpha = mp.findroot(
        lambda a: (1 / a**2 + 1) ** 2 / (1 / a**2 + phi) - (4 / a**2 + 1) ** 2 / (4 / a**2 + phi),
        2,
    )
    add(
        "B: alpha, phi=0.2, modes 1 and 2",
        alpha,
        lambda a: (1 / a**2 + 1) ** 2 / (1 / a**2 + phi),
        lambda a: (4 / a**2 + 1) ** 2 / (4 / a**2 + phi),
    )

    def clamped(alpha: MPFloat, mode: int) -> MPFloat:
        q = mode * mp.pi / (2 * alpha)

        def residual(z: MPFloat) -> MPFloat:
            r = mp.sqrt(z * z + 2 * q * q)
            return z * mp.sin(z) / r + mp.tanh(r) * mp.cos(z)

        z = mp.findroot(residual, (mp.pi / 2, mp.pi), solver="bisect", maxsteps=200)
        return (2 / mp.pi * (z * z / q + q)) ** 2

    alpha = mp.findroot(lambda a: clamped(a, 1) - clamped(a, 2), (mp.mpf("0.9"), mp.mpf("1.1")))
    # Implicit roots are evaluated at working precision; use finite differences for slopes.
    delta = mp.mpf("1e-15")
    slopes = [(clamped(alpha + delta, m) - clamped(alpha - delta, m)) / (2 * delta) for m in (1, 2)]
    rows.append(
        f"| C: alpha, modes 1 and 2 | {mp.nstr(alpha, 14)} | "
        f"{mp.nstr(clamped(alpha, 2) - clamped(alpha, 1), 9)} | "
        f"{mp.nstr(slopes[0], 12)} | {mp.nstr(slopes[1], 12)} | "
        "corner (coefficient); jump (mode) |"
    )
    moment_rows(add)
    alignment_rows(add)
    return rows


def moment_rows(add: SeamRecorder) -> None:
    """Compare the two branches of moment and deflection switches."""
    p0 = 4 / mp.pi**2
    for mid, label in ((False, "U end"), (True, "U mid")):
        factor = 6 if mid else 3

        def moment_series(p: MPFloat, *, mid: bool = mid, factor: int = factor) -> MPFloat:
            u = mp.pi / 2 * mp.sqrt(p)
            return (
                factor
                * sum(
                    (-1) ** n * (1 if mid else 2 * n + 2) * u ** (2 * n) / mp.factorial(2 * n + 3)
                    for n in range(17)
                )
                / (mp.sin(u) / u)
            )

        def moment_direct(p: MPFloat, *, mid: bool = mid, factor: int = factor) -> MPFloat:
            u = mp.pi / 2 * mp.sqrt(p)
            return (
                factor
                * ((u - mp.sin(u)) if mid else (mp.sin(u) - u * mp.cos(u)))
                / (u * u * mp.sin(u))
            )

        add(label, p0, moment_series, moment_direct)
    for uniform, label in ((True, "D uniform"), (False, "D point")):

        def deflection_series(p: MPFloat, *, uniform: bool = uniform) -> MPFloat:
            u = mp.pi / 2 * mp.sqrt(p)
            term = total = mp.mpf(1)
            for n in range(1, 17):
                m = 2 * n + 2
                b = (m + 2) * (m + 1)
                term *= (
                    -u
                    * u
                    * (
                        (b - 2) / mp.mpf((m * (m - 1) - 2) * b)
                        if uniform
                        else mp.mpf(n + 1) / (n * (2 * n + 2) * (2 * n + 3))
                    )
                )
                total += term
            return total / mp.cos(u)

        def deflection_direct(p: MPFloat, *, uniform: bool = uniform) -> MPFloat:
            u = mp.pi / 2 * mp.sqrt(p)
            return (
                24 * (1 / mp.cos(u) - 1 - u * u / 2) / (5 * u**4)
                if uniform
                else 3 * (mp.tan(u) - u) / u**3
            )

        add(label, p0, deflection_series, deflection_direct)


def alignment_rows(add: SeamRecorder) -> None:
    """Compare the finite stability series at both switch surfaces."""

    # Match the finite 14-term series of alignment's fun_f/fun_g.
    def f(v: MPFloat, *, short: bool, is_f: bool) -> MPFloat:
        if short:
            return sum(
                (-1) ** (k - 1)
                * (2 * k if is_f else 1)
                * v ** (2 * k + 1)
                / mp.factorial(2 * k + 1)
                for k in range(1, 15)
            )
        return mp.sin(v) - v * mp.cos(v) if is_f else v - mp.sin(v)

    for switch in (1, 4):
        for component in (True, False):

            def value(
                p: MPFloat, *, side: bool, component: bool = component, switch: int = switch
            ) -> MPFloat:
                w = mp.pi * mp.sqrt(p)
                return (
                    w
                    * f(w, short=side if switch == 1 else False, is_f=component)
                    / (4 * mp.sin(w / 2) * f(w / 2, short=True if switch == 1 else side, is_f=True))
                )

            add(
                f"A: component {0 if component else 1}, switch {switch}",
                switch / mp.pi**2,
                lambda p: value(p, side=True),
                lambda p: value(p, side=False),
            )


def main() -> None:
    """Write the public page with source links, limits, seam families and computed values."""
    page = runpy.run_path(str(ROOT / "tools/check_pages.py"))
    functions = inventory()
    lines = [
        "# Uncertainty scope",
        "",
        page["LANGUAGES"],
        "",
        (
            "Plain calls keep their signatures and result bits. This inventory "
            "prepares a later uncertainty API."
        ),
        (
            "A number or a small record of numbers is in scope. Arrays of "
            "observations, batch calls and helpers need a separate contract."
        ),
        "",
        "Not in this language: " + ", ".join(page["root_functions"](ROOT)),
        "",
        "## Release notes",
        "",
        (
            "Added a source inventory and calculations for formula changes. No "
            "library behavior changes."
        ),
        "",
        "## Technical notes",
        "",
        ("Generated by `python3 tools/oracle/gen_uncertainty_scope.py`; do not edit by hand."),
        f"Computed with mpmath {mp.__version__}, 50 decimal digits; no external source text read.",
        "",
        (
            "All inputs must be finite. Bounds below are mathematical input "
            "domains; intermediate overflow, unrepresentable modes and failed "
            "brackets can still return an error."
        ),
        (
            "All finite-precision outputs also have rounding steps. These "
            "ubiquitous steps are not physical regime changes; their size is at "
            "most a local ulp for smooth, well-conditioned expressions. No "
            "universal caller uncertainty is promised."
        ),
        "",
        (
            "For classification only, use a typical output std_dev of 0.01 in the"
            " stated consistent units, hence a step threshold of 0.0001 (1%). "
            "This is an illustrative caller assumption, not a design value. Scale"
            " it with the caller's units and uncertainty."
        ),
        (
            "A corner means step <= threshold; it includes smooth joins. A jump "
            "means a larger step. A mode component changes by 1, with slopes 0 on"
            " both sides, so every mode crossing is a jump under that assumption."
            " The load/coefficient component is continuous and usually has a "
            "corner."
        ),
        (
            "At a domain boundary there is no numeric result on the invalid side:"
            " step and two-sided slopes are undefined. Error boundaries must not "
            "be smoothed."
        ),
        "",
        "| Function | Decision | Input limits | Seams and source |",
        "|---|---|---|---|",
    ]
    for module, name, _, line in functions:
        limits, seams = details(name, module)
        status = (
            "Not in scope: batch arrays or dispatch helper" if module == "batch" else "In scope"
        )
        lines.append(
            f"| `{name}` | {status} | {limits or 'Not applicable'} | {seams} "
            f"[source](../src/{module}.rs#L{line}) |"
        )
    float_text = (ROOT / "src/float.rs").read_text()
    lines.extend(
        f"| `Float::{name}` | Not in scope: arithmetic trait helper | "
        "Trait contract | [source](../src/float.rs) |"
        for name in re.findall(r"^    fn (\w+)[^;]+;", float_text, re.MULTILINE)
    )
    lines += [
        "",
        (
            "The C f64 and f32 wrappers have the same numeric domains and "
            "decisions as their corresponding Rust functions; output pointers and"
            " error details are binding helpers. Their signatures are pinned "
            "separately."
        ),
        "",
        "### Seam families and one-sided slopes",
        "",
        (
            "P: for every integer m>=1, alpha=sqrt(m(m+1)); compare "
            "(m/alpha+alpha/m)² on the left with mode m+1 on the right. Slopes "
            "are their analytic alpha derivatives. F: k_f=pi⁴ e i m²(m+1)²/l⁴; "
            "slopes l²/(pi² m²) and l²/(pi²(m+1)²). These equations specify every"
            " crossing, not just the first."
        ),
        (
            "B: solve K_m=K_(m+1), K_m=((m/alpha)²+1)²/((m/alpha)²+phi), "
            "retaining only positive denominators and candidates from the source."
            " C: solve K_m=K_(m+1) with the clamped residual in the generator and"
            " the source candidate window. Implicit differentiation gives slopes "
            "-F_alpha/F_k for each branch. The table gives the first crossing as "
            "a reproducible example."
        ),
        (
            "E: beta=cos(2u); the end maximum equals 1 and the interior maximum "
            "has zero beta derivative there. Secant stress multiplies by "
            "sigma*ecc_b and adds sigma; its inverse follows by implicit "
            "differentiation. Equal-end and opposite-end shortcuts are the same "
            "limits; Euler/yield minimum limits can have a corner. R: decoupled "
            "eigenvalue crossings reduce to minima; with coupling the avoided "
            "crossing is smooth."
        ),
        (
            "S0: search-bound, candidate-window, normalization, clamp or "
            "algebraic rearrangement changes preserve the selected root/formula "
            "on both sides, step=0; both slopes equal the derivative of that "
            "root/formula. They are corners by the threshold rule. No empirical "
            "lookup table is present. Search failures and finite-type overflow "
            "have no numeric side to classify."
        ),
        (
            "Z: at p=0, limiting right slopes are pi²*5/48 (uniform moment), "
            "pi²/12 (point moment), pi²/48 (fixed point moment). Fixed uniform "
            "end/mid slopes are pi²/60 and 7pi²/240. Deflection uniform/point "
            "slopes are 61pi²/600 and pi²/10; fixed deflections pi²/40. All "
            "endpoint steps are zero; left slopes are outside the domain."
        ),
        (
            "T: at sigma=0 the step is zero; the right derivative is 0 for n>2, "
            "-0.004e²/sigma_02² for n=2, and negative infinity for 1<n<2. A "
            "linear uncertainty approximation fails near that singular slope. J "
            "is continuously differentiable but changes curvature."
        ),
        (
            "L uses normalized py=c=1 below; the actual beta_x slopes at zero "
            "both equal py/2. A includes both helper switch surfaces. D fixed "
            "uses p four times the displayed point case and slopes one quarter as"
            " large. Finite series early termination contributes rounding-sized "
            "steps; the 50-digit table evaluates all source terms, not a float "
            "rounding simulation."
        ),
        "",
        (
            "The following are right value minus left value and derivatives with "
            "respect to the named seam variable. Other inputs stay fixed. C "
            "slopes use centered differences of width 1e-15 at 50 digits; other "
            "slopes use mpmath differentiation. Nonzero tiny steps at series "
            "switches reflect finite truncation."
        ),
        "",
        ("| Seam and held inputs | Location | Step | Left slope | Right slope | Classification |"),
        "|---|---:|---:|---:|---:|---|",
    ]
    lines += seam_rows()
    lines += [
        "",
        "### C binding inventory",
        "",
        "| Function | Decision | Input limits | Seams and source |",
        "|---|---|---|---|",
    ]
    header = (ROOT / "capi/include/ricemath_stability.h").read_text()
    modules = {name: module for module, name, _, _ in functions}
    for cname in re.findall(r"^.*?\b(rm_stability_\w+)\([^;]+;", header, re.MULTILINE):
        name = cname.removeprefix("rm_stability_").removesuffix("_f32")
        if name in modules and modules[name] != "batch":
            limits, seams = details(name, modules[name])
            lines.append(
                f"| `{cname}` | In scope | {limits} | Same numeric seams as `{name}`; "
                "caller-owned outputs and optional detail. |"
            )
        else:
            lines.append(
                f"| `{cname}` | Not in scope: batch, integer, version or error helper | "
                "C pointer contract | [header](../capi/include/ricemath_stability.h) |"
            )

    lines += ["", page["FOOTER"], ""]
    (ROOT / "docs/uncertainty-scope.md").write_text("\n".join(lines))


if __name__ == "__main__":
    with mp.workdps(50):
        main()
