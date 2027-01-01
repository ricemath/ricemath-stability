"""Write docs/sverif/assertion_bounds.tsv and .md for eighteen suites (F4-T).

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

# Second batch: explicit keyed statements; estimates do not use production values.
REMAINING = [
    "foundation", "stepped_column", "secant_unequal", "beamcolumn_fixed",
    "beamcolumn_deflection", "tangent_modulus", "ltb_mono", "plate_clamped", "plate_free",
]
FILES += REMAINING
S.update({
 ("foundation", "foundation_properties_and_input_errors", 2): (P,(
     "P(k_f=1e6) >= P(k_f=1e5), all other inputs fixed."
 )),
 ("foundation", "foundation_properties_and_input_errors", 3): (P,(
     "P(L=1e8) >= 2 sqrt(k_f E I), allowing relative rounding slack 1e-12."
 )),
 ("foundation", "foundation_properties_and_input_errors", 4): (TR,(
     "P(L)/(2 sqrt(k_f E I)) tends to 1 as L grows; here L=1e8."
 )),
 ("stepped_column", "properties", 1): (RR,(
     "For identical segments the characteristic root equals the Euler load of length "
     "2(l1+l2)."
 )),
 ("stepped_column", "properties", 2): (P,(
     "Increasing either segment inertia increases the first elastic load factor."
 )),
 ("secant_unequal", "rows_and_properties", 8): (P,(
     "At fixed positive ecc_b, stress is nondecreasing as ecc_a/ecc_b rises from -1 to 1."
 )),
 ("secant_unequal", "rows_and_properties", 9): (RR,(
     "The inverse of the forward unequal-end stress recovers sigma, for both f32 and f64."
 )),
 ("beamcolumn_fixed", "properties", 3): (P,(
     "Each fixed-end amplification is finite and strictly increasing on the sampled "
     "loads."
 )),
 ("beamcolumn_fixed", "properties", 4): (P,(
     "The amplification at 4-2 eps exceeds the last sampled value at p=3.9999."
 )),
 ("beamcolumn_fixed", "properties", 5): (TR,(
     "Fixed uniform end amplification is 1 + pi^2 p/60 + O(p^2) at p=1e-6."
 )),
 ("beamcolumn_deflection", "properties", 2): (P,(
     "Each deflection amplification is finite and strictly increasing on the sampled "
     "loads."
 )),
 ("beamcolumn_deflection", "properties", 3): (P,(
     "The amplification at limit-2 eps exceeds its value at 0.999 times the limit."
 )),
 ("beamcolumn_deflection", "properties", 4): (TR,(
     "With z=pi^2 p/4, deflection amplification is 1+c z+O(z^2), c=61/150,2/5,1/10,1/10 "
     "respectively, at p=1e-4."
 )),
 ("tangent_modulus", "properties", 2): (P,(
     "Buckling stress is positive and strictly decreases with slenderness for each "
     "sampled exponent."
 )),
 ("tangent_modulus", "properties", 3): (P,(
     "Tangent-modulus buckling stress is at most the elastic Euler stress."
 )),
 ("tangent_modulus", "properties", 4): (RR,(
     "The returned stress satisfies sigma=(pi/lambda)^2 E_t(sigma), in the caller type."
 )),
 ("ltb_mono", "route_p_properties", 1): (P,(
     "At beta_x=0 the monosymmetric moment equals the doubly symmetric moment with "
     "k=kw=1."
 )),
 ("ltb_mono", "route_p_properties", 2): (P,(
     "Positive beta_x increases the critical moment above its beta_x=0 value."
 )),
 ("ltb_mono", "route_p_properties", 3): (P, "M(beta_x) M(-beta_x)=Py^2 C, C=Cw/Iy+GJ/Py."),
 ("plate_clamped", "properties", 1): (P,(
     "Clamped plate coefficient k is at least 6.97 at the sampled aspect ratios."
 )),
 ("plate_clamped", "properties", 2): (P,(
     "Clamped plate coefficient exceeds the simply supported coefficient."
 )),
 ("plate_clamped", "properties", 3): (P,(
     "Replacing the clamped root by pi/2 gives (alpha/m+m/alpha)^2, the simply supported "
     "coefficient for the selected m."
 )),
 ("plate_clamped", "properties", 4): (P,(
     "The selected half-wave number m is a positive integer exactly representable in T."
 )),
 ("plate_clamped", "properties", 5): (TR,(
     "At alpha=1000 the clamped coefficient is below the square-plate coefficient and "
     "below 6.98."
 )),
 ("plate_clamped", "extreme_aspect_ratios_terminate", 1): (P,(
     "At alpha=10000 the clamped coefficient is in (6.97,6.98) and m>=10000/0.7."
 )),
 ("plate_free", "properties", 1): (P,(
     "For each sampled Poisson ratio the free-edge coefficient strictly decreases as "
     "alpha grows."
 )),
 ("plate_free", "properties", 2): (P, "The free-edge coefficient exceeds 1/alpha^2."),
 ("plate_free", "properties", 3): (P,(
     "The free-edge coefficient is below the simply supported coefficient."
 )),
 ("plate_free", "properties", 4): (TR,(
     "The free-edge coefficient tends to 6(1-nu)/pi^2 at large alpha; alpha=1e6 stands "
     "for the limit."
 )),
})
D.update({
 ("plate_clamped", "properties", 3): ((
     "Put x=alpha/m in exact arithmetic and h=rounded pi/2. The constants "
     "obey PI=2h exactly in f32 and f64, so pi cancels algebraically. "
     "For positive normal arithmetic set u=eps/2 and gamma_n=n*u/(1-n*u). "
     "The reference computes (x+1/x)^2: two independent ratio divisions "
     "have error at most u, their positive sum at most gamma_2, and its "
     "square at most gamma_5. The alternative rounds x (one operation), "
     "then q=h/x (two accumulated), q*q (five), h*h (one), their positive "
     "sum (at most six), and denominator PI*q (at most three). Division "
     "gives at most gamma_10, and the final square at most gamma_21. "
     "Binary factors of two are exact. Thus relative to rounded simple "
     "the difference is at most (gamma_21+gamma_5)/(1-gamma_5). For "
     "eps<=2^-23 this is less than 16 eps, including the final subtraction "
     "and rounding of the bound products. No shared rounding cancellation "
     "between the independently evaluated reciprocal ratios is assumed. "
     "No transcendental evaluation, root residual or truncation enters "
     "this identity; all sampled intermediates are normal. The former "
     "32 eps * simple bound is tightened by two to this 16 eps envelope, "
     "with eps of T, including f32."
 ), "as tight as the estimate", "16 eps * simple"),
 ("plate_clamped", "properties", 4): ((
     "The candidate scan starts at max(1,floor(alpha/0.7)) and advances by "
     "exact unit increments while adjacent integers are representable; "
     "unrepresentable candidates return NotConverged. Interval narrowing "
     "also selects integer candidates. For these successful sampled calls "
     "floor(m)=m, m>=1; conversion f32 to f64 is exact. Error is 0 eps of T; "
     "there is no truncation term. The existing predicate has zero slack."
 ), "as tight as the estimate", "0"),
})

# Partial analytical information is retained even when it does not certify a budget.
M = {
 ("foundation", "foundation_properties_and_input_errors", 2):(
     "Each mode has P_m=A m^2+B k_f/m^2 with B>0; the minimum is nondecreasing in k_f. No"
     " caller-arithmetic error enclosure separating the two computed minima was found; no"
     " eps coefficient is assigned. No series is truncated."
 ),
 ("foundation", "foundation_properties_and_input_errors", 3):(
     "AM-GM gives P_m>=2 sqrt(k_f E I). This exact lower bound does not bound the "
     "downward rounding of the evaluated minimum or the separately evaluated limit. No "
     "certified f64-epsilon budget for the 1e-12 slack was found. No truncation occurs in"
     " this inequality."
 ),
 ("foundation", "foundation_properties_and_input_errors", 4):(
     "Writing t=m/m_star gives P_m/P_cont-1=(t-1/t)^2/2. An adjacent integer has "
     "|m-m_star|<=1, giving an O(m_star^-2) discrete-mode error. This supplies the "
     "truncation form, but not a certified floating enclosure for m_star, the selected "
     "mode and the computed f64 limit; no total epsilon budget was found."
 ),
 ("stepped_column", "properties", 1):(
     "Equal segment properties reduce the characteristic equation to cos(k(l1+l2))=0. The"
     " load error from a phase residual needs |dF/dload| bounded away from zero and "
     "enclosures for sin, cos and sqrt. No such caller-type residual-to-load enclosure "
     "was found. Bisection to adjacent floats is an iteration stopping rule, not a "
     "16-epsilon root-error proof."
 ),
 ("stepped_column", "properties", 2):(
     "The Rayleigh quotient increases when either positive bending stiffness increases. "
     "No floating error enclosure proving separation of the sampled computed roots was "
     "found. Root iteration and transcendental errors need bounds in epsilon of T."
 ),
 ("secant_unequal", "rows_and_properties", 8):(
     "For the moment field the maximum stress is nondecreasing in the end-moment ratio. "
     "The active maximum can switch between an end and an interior point; no floating "
     "enclosure across that switch was found. No numerical epsilon budget is assigned."
 ),
 ("secant_unequal", "rows_and_properties", 9):(
     "A residual r in the forward/inverse relation produces load error bounded locally by"
     " |r|/min|dF/dsigma|. Neither a uniform derivative lower bound nor a total caller-"
     "type forward and bisection residual enclosure was found for this grid. Thus 32 eps "
     "(f32 eps for f32) is not independently certified."
 ),
 ("beamcolumn_fixed", "properties", 3):(
     "The positive-load amplification grows toward its pole at p=4. No rounding enclosure"
     " separating successive computed values, including transcendental evaluation, was "
     "found. There is no finite-difference truncation in this order test."
 ),
 ("beamcolumn_fixed", "properties", 4):(
     "The exact factor diverges at p=4. A floating argument near the pole requires an "
     "enclosure for the distance from the pole and the trig evaluation; none was found in"
     " epsilon of T."
 ),
 ("beamcolumn_fixed", "properties", 5):(
     "Expanding the stated sine formula gives 1+u^2/15+2u^4/315+O(u^6), u^2=pi^2 p/4. The"
     " leading omitted term is pi^4 p^2/2520. No certified tail enclosure plus the "
     "caller-type sqrt, sine and series-evaluation rounding budget was found for p=1e-6; "
     "the existing p^2/20+4 eps total is not certified."
 ),
 ("beamcolumn_deflection", "properties", 2):(
     "The exact deflection functions grow toward their first pole. No error enclosure "
     "separates each pair of sampled computed values in epsilon of T; no derivative "
     "approximation is used."
 ),
 ("beamcolumn_deflection", "properties", 3):(
     "The functions diverge at their pinned or fixed limit. No caller-type enclosure of "
     "the pole distance and the transcendental evaluation was found for limit-2 eps."
 ),
 ("beamcolumn_deflection", "properties", 4):(
     "Taylor expansion of the printed formulas gives the first omitted z^2 terms: 277 "
     "z^2/1680 for pinned uniform, 17 z^2/105 for pinned point, and 17 z^2/1680 for "
     "either fixed case. No combined higher-tail and rounding enclosure was found for the"
     " implemented normalized series and cos division. Thus z^2+4 eps is not "
     "independently certified; eps must be that of T, including f32."
 ),
 ("tangent_modulus", "properties", 2):(
     "The exact positive equilibrium root decreases with slenderness because its left "
     "side increases with stress while pi^2/lambda^2 decreases. No enclosure separating "
     "successive computed roots was found. Bisection termination alone does not bound the"
     " evaluated nonlinear residual in caller-type epsilon."
 ),
 ("tangent_modulus", "properties", 3):(
     "E_t<=E implies the exact root lies below Euler. No bound for the difference of the "
     "two rounded quantities at the smallest nonlinear correction was found in epsilon of"
     " T."
 ),
 ("tangent_modulus", "properties", 4):(
     "The equilibrium residual includes a power-law tangent modulus. A last-bit bisection"
     " interval does not by itself enclose the separately evaluated modulus, and its "
     "stress sensitivity grows with exponent n. No combined exponent-sensitive residual "
     "enclosure justifying 256 eps of T was found."
 ),
 ("ltb_mono", "route_p_properties", 1):(
     "Algebraically Py sqrt(C)=the symmetric moment. The two implementations use "
     "different product, sqrt and hypot paths; no common error enclosure for these libm "
     "evaluations was found. Hence the 16 f64-epsilon budget is not certified."
 ),
 ("ltb_mono", "route_p_properties", 2):(
     "For C>0, a+sqrt(a^2+C) grows with a=beta_x/2. No computed-value separation "
     "enclosure including sqrt rounding was found; no series truncation is involved."
 ),
 ("ltb_mono", "route_p_properties", 3):(
     "The conjugate identity (sqrt(a^2+C)+a)(sqrt(a^2+C)-a)=C proves the exact product. "
     "The test computes Py independently using pi.powi(2)/(l*l), whereas the "
     "implementation uses (pi/l)^2. A full product-error enclosure must cover both paths "
     "and sqrt; no certified 512 f64-epsilon budget was found."
 ),
 ("plate_clamped", "properties", 1):(
     "The rounded decimal 6.97 is not a certified minimum of the transcendental Levy "
     "root. No enclosed global minimum or caller-type root-error margin was found; no "
     "numeric minimum is invented."
 ),
 ("plate_clamped", "properties", 2):(
     "Restricting the admissible displacement field raises the elastic eigenvalue. No "
     "numerical separation enclosure for the two computed coefficients was found in "
     "epsilon of T."
 ),
 ("plate_clamped", "properties", 5):(
     "The long-plate coefficient is the minimum over a continuous wavelength with "
     "discrete spacing O(1/alpha). Its local discrete-minimum correction is O(alpha^-2) "
     "when the continuous minimum is nondegenerate. No enclosed minimizer, curvature or "
     "caller-type root error was found to certify the decimal 6.98 at alpha=1000."
 ),
 ("plate_clamped", "extreme_aspect_ratios_terminate", 1):(
     "The candidate policy in the spec starts near alpha/0.7, but it does not certify the"
     " decimals 6.97 and 6.98 as global spectral bounds. No enclosed minimum and rounding"
     " margin was found for alpha=10000. Termination does not establish numerical "
     "accuracy."
 ),
 ("plate_free", "properties", 1):(
     "Monotonicity requires the first Levy eigenvalue branch as alpha varies. No branch-"
     "wide derivative enclosure and no separation bound for computed roots was found in "
     "epsilon of T."
 ),
 ("plate_free", "properties", 2):(
     "The root search begins above 1/alpha^2, but a bracket policy is not an independent "
     "spectral proof or a rounding margin. No total f64-root plus caller-type final-"
     "rounding enclosure was found."
 ),
 ("plate_free", "properties", 3):(
     "Releasing an edge reduces the exact elastic eigenvalue. No error enclosure "
     "separating the two numerical coefficients was found. The free-edge residual uses "
     "f64 even for f32, so a total bound must also include the final rounding in f32 "
     "epsilon."
 ),
 ("plate_free", "properties", 4):(
     "The small-q determinant expansion motivates 6(1-nu)/pi^2 as alpha tends to "
     "infinity. No remainder enclosure of that expansion at alpha=1e6, combined with the "
     "f64 root residual and final caller-type rounding, was found. The 0.05 relative "
     "slack has no independently supported total estimate here."
 ),
}

# Only these assertion sites compare data rows; ordinal keys are deliberately explicit.
DATA_ROWS = {
    ("foundation", "run", 4): "O",
    ("stepped_column", "replay", 5): "O",
    ("stepped_column", "replay", 6): "X-only",
    ("secant_unequal", "rows_and_properties", 2): "O",
    ("secant_unequal", "rows_and_properties", 3): "X",
}
for _file, _o, _x in (
    ("beamcolumn_fixed", 2, 3), ("beamcolumn_deflection", 2, 3),
    ("tangent_modulus", 5, 6), ("ltb_mono", 2, 3),
    ("plate_clamped", 6, 7), ("plate_free", 6, 7),
):
    DATA_ROWS[(_file, "replay", _o)] = "O"
    DATA_ROWS[(_file, "replay", _x)] = "X"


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

def classify_remaining(f: str, fn: str, n: int, macro: str, body: str) -> str:
    """Classify second-batch assertions without changing first-batch judgement."""
    if (f, fn, n) in DATA_ROWS:
        return "data row bound"
    if (f, fn, n) in S:
        return S[(f, fn, n)][0]
    metadata = ("Err(", '"', "count", ".len()", "rows", "run::<")
    if any(word in body for word in metadata):
        return "not numeric"
    if macro != "assert!":
        return EX
    sys.exit(f"unclassified {f} {fn} {n}")


def classify(f: str, fn: str, n: int, macro: str, body: str) -> str:
    """Return the kind of one assertion."""
    if f in REMAINING:
        return classify_remaining(f, fn, n, macro, body)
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
            b = body if f in REMAINING else bound_of(macro, body)
            route = DATA_ROWS.get((f, fn, n))
            if route is not None:
                if route == "X-only":
                    perm = "1e-12 * abs(oracle)"
                    org = f"header of tests/data/{f}.tsv and tests/data/{f}_f32.tsv (X bound)"
                elif route == "O":
                    perm = "k * EPS * scale of the row"
                    org = f"k column of tests/data/{f}.tsv and tests/data/{f}_f32.tsv"
                else:
                    perm = "k * EPS * scale of the row + abs(x - o)"
                    org = (f"derivation {f}:{fn}:{n} in docs/sverif/assertion_bounds.md; "
                           f"k column of tests/data/{f}.tsv and tests/data/{f}_f32.tsv")
            elif kind == "data row bound":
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

def append_second_batch_notes(markdown: str) -> str:
    """Explain the row-bound derivations and the review limitations."""
    markdown += (
        "\n## Second-batch interpretation\n\n"
        "The remaining 108 records count macro sites (not runtime loop iterations), "
        "including text and count checks. Their bound field retains the complete "
        "normalized macro arguments, including diagnostic text, so the predicate "
        "and its symbolic bound can be checked exactly. The first 108 records "
        "and first-batch review sections are preserved.\n\n"
        "No estimate found means the partial mathematical analysis does not "
        "certify a total rounding/truncation budget; the historical tolerance "
        "is retained and the keyed F4-T obligation remains open. No tolerance "
        "is inferred from a passing run or from the fixture mirror for a "
        "different property input. eps always belongs to the caller type.\n"
    )
    for (f, fn, n), route in DATA_ROWS.items():
        if route != "X":
            continue
        markdown += (
            f"\n## {f}:{fn}:{n}\n\n"
            "Route X data-row bound: the triangle inequality gives "
            "|y-x| <= |y-o| + |o-x| <= k eps scale + |o-x|. "
            "The first term is the k-column bound of the matching input-type row; "
            "the second is the observed difference of the independent references. "
            "This does not assert an independent X-to-O accuracy budget. "
            "The test evaluates the displayed expression in f64 after converting "
            "the result, using the epsilon of the original caller type.\n"
        )
    return markdown


def main() -> None:
    """Write or check the review documents and their standalone package copies."""
    r = rows()
    tsv = "".join("\t".join(x) + "\n" for x in r)
    md = ["# Assertion bounds of the eighteen validation suites (F4-T)\n",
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
            est = M.get(key, (
                "No rounding or truncation estimate is recorded for this bound in the "
                "spec validation text or the source; none is invented here."
            ))
        md += [
            f"## {f}:{x[1]}:{x[2]}\n", f"- Kind: {x[3]}", f"- Statement: {st}",
            f"- Bound in the test: `{x[4]}`",
            f"- Estimate: {est}", f"- Result: {res}\n",
        ]
    followups = Path("docs/sverif/followups.md").read_text()
    f4t = "## F4-T" + followups.split("## F4-T", 1)[1].split("\n## ", 1)[0]
    markdown = "\n".join(md) + "\n"
    first_markdown = markdown.split("## foundation:", 1)[0].rstrip() + "\n"
    first_markdown = first_markdown.replace("eighteen validation suites", "first nine suites", 1)
    markdown = append_second_batch_notes(markdown)
    first_tsv = "".join("\t".join(x) + "\n" for x in r if x[0][6:-3] not in REMAINING)
    remaining_tsv = "".join("\t".join(x) + "\n" for x in r if x[0][6:-3] in REMAINING)
    outputs = {
        Path("docs/sverif/assertion_bounds.tsv"): tsv,
        Path("docs/sverif/assertion_bounds.md"): markdown,
        Path("tests/sverif/generated/assertion_bounds.tsv"): first_tsv,
        Path("tests/sverif/generated/assertion_bounds.md"): first_markdown,
        Path("tests/sverif/generated/assertion_bounds_remaining.tsv"): remaining_tsv,
        Path("tests/sverif/generated/assertion_bounds_remaining.md"): (
            "# Remaining nine suites (F4-T)\n\n## foundation:"
            + markdown.split("## foundation:", 1)[1]
        ),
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
