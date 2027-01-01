"""Write docs/sverif/assertion_bounds.tsv and .md for the first nine suites (F4-T).

The test text is the source of truth for the bound column; the tables below hold only
the review judgement. Run: python3 -B -I tools/sverif/assertion_bounds.py [--check]
"""
import re
import sys
from pathlib import Path

FILES = [
    "euler", "secant", "johnson", "alignment", "alignment_inverse",
    "torsional", "ltb", "plate", "beamcolumn",
]
NA = "no estimate found"
P, RR, TR, EX = "property", "root residual", "truncation", "exact"
# (kind, statement) for each numeric assertion that is not a data row bound or not numeric.
S = {
 ("euler", "slenderness_inverts_stress", 1): (P, "euler_stress(E, euler_slenderness(E, s)) = s."),
 ("euler", "doubling_the_length_quarters_the_load", 1): (P, (
     "euler_load(E, I, 2L) = euler_load(E, I, L) / 4 (f64)."
 )),
 ("euler", "doubling_the_length_quarters_the_load", 2): (P, (
     "euler_stress(E, 2 lambda) = euler_stress(E, lambda) / 4 (f32)."
 )),
 ("secant", "inverse_gives_the_yield_stress_back", 1): (RR, (
     "secant_max_stress(secant_yield_stress(sy, E, lambda, ecc), E, lambda, "
     "ecc) = sy."
 )),
 ("secant", "inverse_gives_the_yield_stress_back", 2): (P, (
     "The yield load is below the Euler stress and below sy (strict order)."
 )),
 ("secant", "stress_rises_with_load_and_eccentricity", 1): (P, (
     "The maximum stress rises with the load (strict order)."
 )),
 ("secant", "stress_rises_with_load_and_eccentricity", 2): (P, (
     "The maximum stress rises with the eccentricity (strict order)."
 )),
 ("secant", "stress_rises_with_load_and_eccentricity", 3): (TR, (
     "For a small load sec(x) = 1 + x^2/2 + ..., so the stress tends to "
     "sigma (1 + ecc)."
 )),
 ("johnson", "parabola_meets_euler_at_the_transition", 1): (P, (
     "At the transition slenderness the Johnson stress is sy / 2."
 )),
 ("johnson", "parabola_meets_euler_at_the_transition", 2): (P, (
     "The Johnson stress just below the transition equals the Euler stress "
     "just above it (continuity)."
 )),
 ("johnson", "parabola_meets_euler_at_the_transition", 3): (TR, (
     "The one-sided finite difference of the Johnson curve (step h) tends to "
     "-sy / lambda_t."
 )),
 ("johnson", "parabola_meets_euler_at_the_transition", 4): (TR, (
     "The one-sided finite difference of the Euler curve (step h) tends to "
     "-sy / lambda_t."
 )),
 ("johnson", "rankine_is_below_yield_and_euler", 1): (P, (
     "The Rankine stress is below sy and below the Euler stress (strict "
     "order)."
 )),
 ("alignment", "symmetric_in_the_two_ends", 1): (P, "k_braced(ga, gb) = k_braced(gb, ga)."),
 ("alignment", "symmetric_in_the_two_ends", 2): (P, "k_sway(ga, gb) = k_sway(gb, ga)."),
 ("alignment", "factor_rises_with_equal_end_restraint", 1): (P, (
     "k_braced(g, g) rises with g (strict order)."
 )),
 ("alignment", "factor_rises_with_equal_end_restraint", 2): (P, (
     "k_sway(g, g) rises with g (strict order)."
 )),
 ("alignment", "end_limits", 1): (TR, (
     "k_braced(G -> 0, G -> 0) tends to 1/2 (fixed ends); G = 1e-9 stands "
     "for the limit."
 )),
 ("alignment", "end_limits", 2): (TR, (
     "k_braced(G -> inf, G -> inf) tends to 1 (pinned ends); G = 1e9 stands "
     "for the limit."
 )),
 ("alignment", "end_limits", 3): (TR, (
     "k_sway(G -> 0, G -> 0) tends to 1; G = 1e-9 stands for the limit."
 )),
 ("alignment", "end_limits", 4): (TR, (
     "k_sway(G -> 0, G -> inf) tends to 2; the limit is stood for by G = "
     "1e-9 and 1e9."
 )),
 ("alignment_inverse", "round_trips_and_properties", 1): (
     RR, "k_braced(g_for_k_braced(k, gb), gb) = k."),
 ("alignment_inverse", "round_trips_and_properties", 2): (
     RR, "k_sway(g_for_k_sway(k, gb), gb) = k."),
 ("alignment_inverse", "round_trips_and_properties", 4): (P, (
     "The first stability function decreases with the axial load ratio "
     "(strict order)."
 )),
 ("torsional", "coupled_load_is_below_each_flexural_load", 1): (P, (
     "The coupled load is below px, py and pz (strict order)."
 )),
 ("torsional", "symmetric_at_full_h_is_the_minimum", 1): (P, (
     "With h = 1 the symmetric load is min(py, pz)."
 )),
 ("torsional", "zero_x_offset_matches_the_symmetric_root", 1): (RR, (
     "With x0 = 0 the coupled load is min(px, symmetric root with h = 1 - "
     "(y0 / r0)^2)."
 )),
 ("ltb", "length_inverts_moment", 1): (P, "ltb_length(ltb_moment(L)) = L."),
 ("ltb", "moment_falls_with_span", 1): (P, (
     "The critical moment falls as the span grows (strict order)."
 )),
 ("ltb", "zero_warping_has_the_torsional_limit", 1): (P, (
     "With cw = 0 the moment is pi / L sqrt(E Iy G J)."
 )),
 ("plate", "whole_numbers_have_coefficient_four", 1): (P, (
     "For whole alpha = m the coefficient is k = 4."
 )),
 ("plate", "whole_numbers_have_coefficient_four", 2): (P, (
     "For whole alpha = m the half-wave number is m."
 )),
 ("plate", "coefficient_is_at_least_four", 1): (P, "k >= 4 for alpha from 0.2 to 20."),
 ("plate", "continuous_across_a_crossing", 1): (TR, (
     "k is continuous at alpha = sqrt(m (m + 1)); the two sides at relative "
     "distance 1e-12 differ by the slope times the distance."
 )),
 ("plate", "biaxial_with_phi_zero_matches_compression", 1): (P, (
     "plate_k_biaxial(alpha, 0) k = plate_k_compression(alpha) k."
 )),
 ("plate", "biaxial_with_phi_zero_matches_compression", 2): (P, (
     "plate_k_biaxial(alpha, 0) m = plate_k_compression(alpha) m."
 )),
 ("beamcolumn", "properties", 4): (P, (
     "All three amplification factors rise with the load ratio p (strict "
     "order)."
 )),
 ("beamcolumn", "equal_end_moments_give_the_secant", 1): (P, (
     "With beta = 1 the factor is 1 / cos(pi / 2 sqrt(p))."
 )),
}
# Derived estimates: key -> (estimate text, result, permitted bound).
D = {
 ("euler", "doubling_the_length_quarters_the_load", 1): ((
     "euler_load computes q = pi / L, then q * q * e * i. Doubling L halves "
     "q exactly (binary scaling by 2, no rounding), so q * q scales by "
     "exactly 1/4 and the products by the same exact factor while no "
     "overflow or subnormal occurs. The rounding error is 0 eps. The test "
     "had 4 eps p1."
 ), "as tight as the estimate", "0"),
 ("euler", "doubling_the_length_quarters_the_load", 2): ((
     "euler_stress computes q = pi / lambda, then q * q * e. Doubling lambda "
     "halves q exactly, so the result scales by exactly 1/4. The rounding "
     "error is 0 eps. The test had 4 eps s1 (f32 epsilon)."
 ), "as tight as the estimate", "0"),
 ("alignment", "symmetric_in_the_two_ends", 1): ((
     "k_braced uses only ga * gb * 0.25 and (ga + gb) * 0.5 of the two ends. "
     "IEEE multiplication and addition are commutative, so the swap changes "
     "no bit. (ga * gb) * 0.25 is the same product in both orders. The "
     "rounding difference is 0 eps. The test had 4 eps."
 ), "as tight as the estimate", "0"),
 ("alignment", "symmetric_in_the_two_ends", 2): ((
     "k_sway uses only ga + gb and ga * gb of the two ends; both are "
     "commutative in IEEE arithmetic. The swap changes no bit. The rounding "
     "difference is 0 eps. The test had 4 eps."
 ), "as tight as the estimate", "0"),
}

def macros(text: str) -> list:
    """List every assertion macro as (function, ordinal, macro, body)."""
    fn = None
    n = 0
    out = []
    for m in re.finditer(r"\bfn\s+(\w+)|\b(assert(?:_eq|_ne)?!)\s*\(", text):
        if m.group(1):
            fn, n = m.group(1), 0
            continue
        i = m.end()
        depth = 1
        while depth:
            c = text[i]
            if c == "(":
                depth += 1
            elif c == ")":
                depth -= 1
            i += 1
        body = " ".join(text[m.end():i - 1].split())
        n += 1
        out.append((fn, n, m.group(2), body))
    return out

def bound_of(macro: str, body: str) -> str:
    """Return the bound text of one assertion."""
    if macro != "assert!":
        return body
    body = re.sub(r', "[^"]*"$', "", body)
    m = re.search(r"\)\.abs\(\)\s*(<=|<)\s*(.*)$", body)
    if m:
        return m.group(1) + " " + m.group(2)
    return body

def classify(f: str, fn: str, n: int, macro: str, body: str) -> str:
    """Return the kind of one assertion."""
    if "matches!(" in body or ".is_ok()" in body or "fields.len()" in body:
        return "not numeric"
    if ".rows" in body or body.startswith(("rows >", "errors >")):
        return "not numeric"
    if f == "alignment_inverse" and fn == "run" and n == 3:
        return "data row bound"
    if (f, fn, n) in S:
        return S[(f, fn, n)][0]
    if macro != "assert!" or "to_bits" in body:
        return EX
    sys.exit(f"unclassified {f} {fn} {n}")

def rows() -> list:
    """Build the seven-field records."""
    res = []
    for f in FILES:
        text = Path(f"tests/{f}.rs").read_text()
        for fn, n, macro, body in macros(text):
            kind = classify(f, fn, n, macro, body)
            b = bound_of(macro, body)
            if kind == "data row bound":
                perm, org = "k * EPS * scale of the row", (
                    "k column of tests/data/alignment_inverse.tsv and "
                    "tests/data/alignment_inverse_f32.tsv"
                )
            elif kind == "not numeric":
                perm, org = "not numeric", (
                    f"spec/{f}.yaml validation route P (fixture row and error counts, error "
                    f"names, input checks)"
                )
            elif kind == EX:
                perm, org = "exact", (
                    f"spec/{f}.yaml validation route P (bit-exact or exact-value property)"
                )
            elif (f, fn, n) in D:
                perm, org = D[(f, fn, n)][2], (
                    f"derivation {f}:{fn}:{n} in docs/sverif/assertion_bounds.md"
                )
            else:
                perm, org = NA, f"none found; F4-T entry {f}:{fn}:{n} in docs/sverif/followups.md"
            res.append((f"tests/{f}.rs", fn, str(n), kind, b.replace("\t", " "), perm, org))
    return res

def main() -> None:
    """Write or check the review documents and their standalone package copies."""
    r = rows()
    tsv = "".join("\t".join(x) + "\n" for x in r)
    md = ["# Assertion bounds of the first nine suites (F4-T)\n",
          (
              "Generated by `tools/sverif/assertion_bounds.py` from "
              "`docs/sverif/assertion_bounds.tsv`."
          ),
          (
              "Units: eps is the epsilon of the type under test (f32 epsilon for "
              "f32). A result is one of"
          ),
          (
              "`as tight as the estimate`, `wider than the estimate by the factor N`, "
              "`no estimate found`."
          ),
          (
              "A missing estimate is kept in `followups.md` under F4-T with its key "
              "`file:function:number`.\n"
          )]
    for x in r:
        f = x[0][6:-3]
        key = (f, x[1], int(x[2]))
        if x[3] not in (P, RR, TR):
            continue
        st = S[key][1]
        est, res, _ = D.get(key, (None, NA, None))
        if est is None:
            est = (
                "No rounding or truncation estimate is recorded for this bound in the "
                "spec validation text or the source; none is invented here."
            )
        md += [
            f"## {f}:{x[1]}:{x[2]}\n", f"- Kind: {x[3]}", f"- Statement: {st}",
            f"- Bound in the test: `{x[4]}`",
            f"- Estimate: {est}", f"- Result: {res}\n",
        ]
    followups = Path("docs/sverif/followups.md").read_text()
    f4t = "## F4-T" + followups.split("## F4-T", 1)[1].split("\n## ", 1)[0]
    markdown = "\n".join(md) + "\n"
    outputs = {
        Path("docs/sverif/assertion_bounds.tsv"): tsv,
        Path("docs/sverif/assertion_bounds.md"): markdown,
        Path("tests/sverif/generated/assertion_bounds.tsv"): tsv,
        Path("tests/sverif/generated/assertion_bounds.md"): markdown,
        Path("tests/sverif/generated/assertion_bounds_followups.md"): f4t,
    }
    if "--check" in sys.argv:
        stale = [str(path) for path, text in outputs.items()
                 if not path.is_file() or path.read_text() != text]
        if stale:
            sys.exit("assertion bound evidence differs: " + ", ".join(stale)
                     + "; run tools/sverif/assertion_bounds.py")
        print(f"assertion bounds: {len(r)} records and package evidence match repository")
        return
    for path, text in outputs.items():
        path.write_text(text)
    for x in r:
        if x[5] == NA:
            print(f"{x[0][6:-3]}:{x[1]}:{x[2]}")

main()
