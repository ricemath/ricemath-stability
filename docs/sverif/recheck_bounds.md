# Independent recalculation of F4-T after R5

Date: 2027-01-01. Inspected base: `99044dbb77ddc50f3c4baef4a79eb87df3224c98`.
This is a new calculation from the formulas in the repository and the actual
assertions in the eighteen named test files. It does not copy an estimate from
`assertion_bounds.md`. That document and its 216-site TSV were read to identify
and compare the obligations. All 67 sites of kind property, root residual or
truncation are accounted for below. Keys abbreviate `tests/<module>.rs`.

The distinction between a mathematical error and a total numerical error matters:
let e_f denote an absolute error enclosure for evaluating f in the caller type,
e_root the additional root-location uncertainty, and u=epsilon/2. For two
independent evaluations of an exact identity the required bound is e_left+e_right,
plus rounding in the assertion. For an order assertion with exact gap d the
sufficient condition is e_left+e_right<d. A formula for d is not a certified
bound on those errors. No successful test is used to infer a permitted tolerance.
No libm ulp guarantee is assumed without proof. All formulas below are derived
from the repository contracts, not from an unread mechanics text.

For basic normal arithmetic, multiplication/division each add a factor in
[1-u,1+u]; a sum of positive quantities takes the larger relative input error
and one new factor. Define gamma(n)=n*u/(1-n*u). Exact binary rescaling and
commutation introduce no error. These rules supply the supported exact cases
and the independent basic-arithmetic calculation below.

## First nine suites: 38 recalculated sites

| Key | New calculation and numerical-error obligation | Comparison/disposition |
|---|---|---|
| euler:slenderness_inverts_stress:1 | Writing each sqrt error as a,b and the slenderness division/product errors as c,d gives lambda_hat/lambda=(1+a)(1+c)(1+d)/(1+b). Stress recovery squares the reciprocal and adds the final division/product errors. To first order its relative error is bounded by 2(abs(a)+abs(b)+abs(c)+abs(d))+4u; the shared pi cancels algebraically. A proved sqrt enclosure is needed before certifying 4 epsilon. | More explicit conditional estimate; total bound remains missing. |
| euler:doubling_the_length_quarters_the_load:1 | RN(pi/(2L))=RN(pi/L)/2; every subsequent normal product commutes with this binary rescaling. P(2L)=P(L)/4 bit for bit at the tested inputs, so the comparison error is zero. | Agrees: 0. |
| euler:doubling_the_length_quarters_the_load:2 | The same rescaling argument applies to the f32 stress chain without the inertia product. Multiplication by four in the assertion is exact. | Agrees: 0. |
| secant:inverse_gives_the_yield_stress_back:1 | Put H(s)=s(1+c sec(v)), v=lambda sqrt(s/E)/2. Then H'=1+c sec(v)+(c v/2) sec(v) tan(v). A root-location interval of radius b needs max(H')b+e_H, including inverse residual error; this cannot be inferred from bisection iterations alone. | Newly explicit derivative; no certified total bound for 1e-9 sy. |
| secant:inverse_gives_the_yield_stress_back:2 | H(0)=0 and H(sy)>sy for c>0; H increases before the Euler pole. Exact gaps are sy-s_star and se-s_star. Each needs its own evaluation enclosure smaller than the gap. | Still missing numerical gap enclosure. |
| secant:stress_rises_with_load_and_eccentricity:1 | H'>1 before the pole, so H(60)-H(50)>10 at E=200000, lambda=120,c=0.1. Certification needs e_H(50)+e_H(60)<10. | New positive gap; total evaluation bound remains missing. |
| secant:stress_rises_with_load_and_eccentricity:2 | H(s,0.2)-H(s,0.1)=0.1s sec(v)>5 at s=50. Certification needs the sum of evaluation errors below 5. | New positive gap; total evaluation bound remains missing. |
| secant:stress_rises_with_load_and_eccentricity:3 | At s=1e-6, c=0.3, lambda=120, v^2=1.8e-8. The exact difference from s(1+c) is sc(sec(v)-1); its leading term is 2.7e-15, next 2.025e-23. Add evaluation and decimal-input errors before comparison with 1e-14. | New truncation calculation; total error remains uncertified. |
| johnson:parabola_meets_euler_at_the_transition:1 | With t=lambda/lambda_t, J=sy(1-t^2/2). If computed t=1+d, J-sy/2=-sy(d+d^2/2), before subtraction/product rounding. Even the alternate Euler branch needs a transition-evaluation enclosure. | New sensitivity formula; total bound missing. |
| johnson:parabola_meets_euler_at_the_transition:2 | The exact first derivative magnitude at the join is sy/lambda_t. Adjacent normal floats are within 2u lambda_t per side, giving a leading gap at most 4u sy. Add transition, branch and evaluation errors; 1e-9 sy is not derived from that alone. | New local gap estimate; total bound missing. |
| johnson:parabola_meets_euler_at_the_transition:3 | Set h=r lambda_t, r=1e-4. The exact left secant derivative divided by -sy/lambda_t is 1-r/2. Its relative truncation error is exactly 5e-5. Evaluation errors are amplified by 1/h. | New exact truncation error; total bound missing. |
| johnson:parabola_meets_euler_at_the_transition:4 | The Euler right secant derivative divided by -sy/lambda_t is (2+r)/(2(1+r)^2). Relative error is (3r+2r^2)/(2(1+r)^2), about 1.499800025e-4. Add cancellation-amplified evaluation error. | New exact truncation error; total bound missing. |
| johnson:rankine_is_below_yield_and_euler:1 | For a=sy/se>0, R=sy/(1+a); gaps sy-R=sy*a/(1+a), se-R=se/(1+a). Compare their minima on the four tested lambdas with summed evaluation errors. | New exact gaps; no total enclosure. |
| alignment:symmetric_in_the_two_ends:1 | Only ga*gb and ga+gb carry the ends into the braced residual. Both rounded operations commute, leaving every bisection decision and final division unchanged. | Agrees: 0. |
| alignment:symmetric_in_the_two_ends:2 | Sway also carries ends only through product and sum. Swapping leaves the computed residual function unchanged at every trial. | Agrees: 0. |
| alignment:factor_rises_with_equal_end_restraint:1 | For the pole-free residual F(x,g), implicit differentiation gives dK/dg=(pi/x^2) F_g/F_x. Numerical proof needs signs of both derivatives and e_K(g_i)+e_K(g_(i+1)) below each positive gap. | Still missing derivative/root enclosures. |
| alignment:factor_rises_with_equal_end_restraint:2 | The same implicit derivative applies to the sway residual, using its own branch interval. A sign or a test pass supplies no lower bound for the computed-value gap. | Still missing derivative/root enclosures. |
| alignment:end_limits:1 | Equal small g on the braced branch, x=2pi-d: the two terms of order 1/g in the printed equation give d=2pi*g+O(g^2), hence K-1/2=g/2+O(g^2). At g=1e-9 the leading error is 5e-10. | New leading term; no tail plus floating enclosure. |
| alignment:end_limits:2 | Equal large g, x=pi+d: leading balance g^2*pi^2/4-g*pi/d=0 gives d=4/(pi*g), hence 1-K=4/(pi^2*g)+O(g^-2), about 4.05285e-10. | New leading term; no total enclosure. |
| alignment:end_limits:3 | Equal small g sway: x=pi-d, balance -3/g+pi/d=0 gives d=pi*g/3, hence K-1=g/3+O(g^2), about 3.33333e-10. | New leading term; no total enclosure. |
| alignment:end_limits:4 | With ga=a small and gb=b large, near x=pi/2+d, the sway equation gives d=(36/b-a*pi^2/4)/(3*pi^2) to first order. Therefore K-2=4a/(3pi^2)-192/(pi^4*b), about -1.83598e-9 for a=1e-9,b=1e9. | New leading term; no tail plus floating enclosure. |
| alignment_inverse:round_trips_and_properties:1 | Inverse rounding causes delta_ga; forward root error obeys abs(delta_K)<=pi/x^2*(abs(F_ga delta_ga)+e_F)/min(abs(F_x)), plus bisection and division error. | New conditional estimate; no derivative or residual enclosure. |
| alignment_inverse:round_trips_and_properties:2 | Use the same implicit-root bound with the sway F and its inverse rational expression; its denominator must also be enclosed away from zero. | New conditional estimate; no total bound. |
| alignment_inverse:round_trips_and_properties:4 | For S(w)=w(sin(w)-w cos(w))/(2-2cos(w)-w sin(w)), differentiate with quotient rule and w=pi sqrt(p). Need negative derivative on each sampled interval and error less than adjacent exact gap; cancellation at p=0 requires its separate series branch. | Still no certified numerical separation. |
| torsional:coupled_load_is_below_each_flexural_load:1 | The cubic root P_star has gaps min(px,py,pz)-P_star. A residual enclosure e_F gives load uncertainty e_F/min(abs(F')), plus root bracket and final rounding. | Still missing derivative and residual enclosures. |
| torsional:symmetric_at_full_h_is_the_minimum:1 | At h=1, (P-py)(P-pz)=0. Exact error is zero; a generic quadratic evaluation may still round, especially near repeated roots. Need the actual scaled sqrt path enclosed, not just polynomial factorization. | Still no certified 4 epsilon enclosure. |
| torsional:zero_x_offset_matches_the_symmetric_root:1 | At x0=0 the cubic factors into (P-px) times the h-quadratic. Two computed root paths need e_cubic+e_quadratic plus rounded h sensitivity; near repeated roots a linear residual-to-root bound may fail. | Still no certified 64 epsilon enclosure. |
| ltb:length_inverts_moment:1 | M(L)=C L^-1 sqrt(A+B/L^2). Then abs(d log M/d log L)=1+(B/L^2)/(A+B/L^2) lies in [1,2]. Inverting does not amplify relative moment error above one, but forward/inverse sqrt/hypot errors must be added. | New conditioning bound; total budget missing. |
| ltb:moment_falls_with_span:1 | The same logarithmic derivative lies in [-2,-1]; for L2>L1, M(L2)/M(L1)<=L1/L2. This gives a positive margin to compare with numerical errors. | New quantitative margin; total budget missing. |
| ltb:zero_warping_has_the_torsional_limit:1 | With Cw=0 both paths reduce algebraically to C/L, but differently grouped products/square roots contribute separately. A product/sqrt relative enclosure rho requires abs(delta)<=rho*M on each path, then sum the two. | Still missing proved sqrt/path budget. |
| plate:whole_numbers_have_coefficient_four:1 | At integer alpha=m, the two ratios are exactly 1, their sum exactly 2 and square exactly 4. Adjacent integer mode has strictly larger exact coefficient; proving rounded candidate selection also needs its comparison margin. | New zero error on the chosen candidate; mode comparison remains to certify. |
| plate:whole_numbers_have_coefficient_four:2 | floor(alpha)=alpha for tested small integers, and alpha+1 is exact. The returned mode is exact if the candidate comparison selects alpha; this needs the same comparison margin as the coefficient. | Still missing comparison enclosure. |
| plate:coefficient_is_at_least_four:1 | In exact arithmetic k-4=(m/alpha-alpha/m)^2>=0. Without directed evaluation, independent rounded reciprocal divisions may move the sum toward 2; proving no downward crossing needs a rounded reciprocal-sum argument. | Still missing one-sided numerical enclosure. |
| plate:continuous_across_a_crossing:1 | k_m(a)=m^2/a^2+2+a^2/m^2. Its logarithmic derivative is 2(a^2/m^2-m^2/a^2). At a^2=m(m+1), magnitudes on both branches equal 2((m+1)/m-m/(m+1))<=3. For relative steps 1e-12 the absolute two-sided gap is at most 6e-12+O(1e-24), plus evaluation error. | New finite-step estimate; total budget missing. |
| plate:biaxial_with_phi_zero_matches_compression:1 | Both exact coefficients equal (r+1/r)^2 with r=m/alpha. Numerical difference is bounded by the sum of the rational-mu path error and reciprocal-sum path error, conditional on matching modes. | Still missing path/comparison budget. |
| plate:biaxial_with_phi_zero_matches_compression:2 | Both exact candidate searches have m0=floor(max(alpha,1)) at phi=0; sqrt(1)=1. Matching rounded candidate decisions require a coefficient gap larger than their evaluation errors. | Still missing comparison enclosure; integer error otherwise 0. |
| beamcolumn:properties:4 | Uniform=2(sec(u)-1)/u^2, point=tan(u)/u, equal moments=sec(u). Each has a positive-power series in u^2 before its first pole; successive exact gaps are positive. Numerical proof needs tail/evaluation errors below those gaps, including series joins. | Still missing total numerical separation. |
| beamcolumn:equal_end_moments_give_the_secant:1 | At beta=1, sqrt(2-2cos(2u))/sin(2u)=sec(u) on 0<u<pi/2. Cancellation in the first representation contributes e_cos/(1-cos(2u)) to relative error. Add sqrt, sin and division error before comparing with 16 epsilon. | New conditioning term; total budget missing. |

## Remaining nine suites: 29 recalculated sites

| Key | New calculation and numerical-error obligation | Comparison/disposition |
|---|---|---|
| foundation:foundation_properties_and_input_errors:2 | P_m=A m^2+B k_f/m^2. For the tested l=4, the continuous optimum remains below 1 for k_f=1e5 and 1e6, so m=1 minimizes both. Their exact load gap is 9e5*16/pi^2, about 1.45903e6; sum the two evaluation errors. | New explicit positive gap; total bound missing. |
| foundation:foundation_properties_and_input_errors:3 | For every integer m, A m^2+B/m^2>=2sqrt(AB). The one-sided assertion needs e_P+e_limit<1e-12*limit after bound-product rounding. Mode choice cannot invalidate the exact lower bound. | New conditional budget; floating enclosure missing. |
| foundation:foundation_properties_and_input_errors:4 | Let M=(L/pi)(k_f/(EI))^(1/4). Choose an integer within 1/2 of M. With d=1/(2M), P/P_cont-1<=((1+d)-1/(1+d))^2/2. At L=1e8, E=200e9,I=8e-6,k_f=1e6 this is about 6.24209e-16. Add evaluation and mode-selection uncertainty. | Sharper nearest-integer truncation than the old adjacent-integer estimate; total budget missing. |
| stepped_column:properties:1 | Identical segments give cos(k(l1+l2))=0, k^2=P/(EI). At the first root abs(dF/dP)=pi/(4P); thus an absolute phase-equation error r gives first-order relative load error 4abs(r)/pi. Add root bracket and reference Euler error. | New explicit sensitivity; total bound missing. |
| stepped_column:properties:2 | For an eigenfunction y, delta_P=integral(delta_EI*y''^2)/integral(n*y'^2) to first order. Strict increase needs positive curvature energy in the changed segment and a computed-root margin greater than both numerical errors. | Still missing computable spectral/error margins. |
| secant_unequal:rows_and_properties:8 | Set beta=ecc_a/ecc_b. Interior A^2=(beta^2-2 beta cos(2u)+1)/sin(2u)^2. Hence d(A^2)/d beta=2(beta-cos(2u))/sin(2u)^2>0 on the interior branch; the end branch is constant. At switching the exact gap can be zero, so nondecreasing rounded values need branch-specific error enclosures. | New derivative; no numerical separation at branch joins. |
| secant_unequal:rows_and_properties:9 | For H(s)=s(1+b A(u(s))), H'=1+b A+(b u/2)A_u. Inverse recovery error needs (e_forward+e_inverse_residual)/min(H') plus bracket and rounding error, across active branches. | New conditional error; no certified 32 epsilon envelope. |
| beamcolumn_fixed:properties:3 | Their first poles occur at u=pi (p=4); positive series coefficients establish exact growth below the pole. For each consecutive pair require e_left+e_right below the exact function gap. | Still missing evaluation/series enclosures. |
| beamcolumn_fixed:properties:4 | At p=4-d, pi-u=pi*d/8+O(d^2). The uniform-end and point factors grow as 24/(pi^2*d) and 16/(pi^2*d); uniform-mid grows as 48/(pi^2*d). With d=2epsilon, argument error comparable to d can dominate, so asymptotic size alone cannot certify the test. | New pole constants; total near-pole error missing. |
| beamcolumn_fixed:properties:5 | From cot(u)=1/u-u/3-u^3/45-2u^5/945-..., end=3(1-u cot(u))/u^2=1+u^2/15+2u^4/315+u^6/1575+.... At p=1e-6 the leading omitted p term is pi^4*p^2/2520, about 3.86544e-14, versus p^2/20=5e-14. Need higher tail and arithmetic budget including subtraction. | Independently agrees with leading coefficient; total bound missing. |
| beamcolumn_deflection:properties:2 | Pinned uniform and point have positive Taylor coefficients in z=u^2; fixed cases use the point formula at u/2. Positive exact increments still require numerical errors below each sampled increment. | Still missing numerical separation. |
| beamcolumn_deflection:properties:3 | Near p=1-d pinned sec/tan diverge as 1/d; fixed point forms diverge as 1/(4-p). Rounded pi and sqrt change the pole distance. The error bound therefore needs a certified distance interval, not just an asymptotic. | Still missing near-pole enclosure. |
| beamcolumn_deflection:properties:4 | sec(u)=1+z/2+5z^2/24+61z^3/720+1385z^4/40320+... gives pinned uniform 1+61z/150+277z^2/1680+.... tan(u)/u=1+z/3+2z^2/15+17z^3/315+... gives pinned deflection point 1+2z/5+17z^2/105+.... Replacing u by u/2 gives fixed terms 1+z/10+17z^2/1680+.... At p=1e-4 each z^2 coefficient is below 1; higher tails and rounding remain to enclose. | Independently agrees with all four first omitted coefficients; total bound missing. |
| tangent_modulus:properties:2 | Write equilibrium as G(s)=s[1+a(s/sy)^(n-1)]-C=0, C=pi^2 E/lambda^2. G'=1+n a(s/sy)^(n-1)>0. Implicit derivative ds/dlambda=-2C/(lambda G')<0. Adjacent root gaps still need enclosures. | New derivative; total separation missing. |
| tangent_modulus:properties:3 | With a>0, equilibrium implies C-s=a*s*(s/sy)^(n-1)>0. At small s and large n this may be below one ulp; numerical Euler/root comparison needs a one-sided error proof. | New exact gap; one-sided enclosure missing. |
| tangent_modulus:properties:4 | Let t=a(s/sy)^(n-1). The relative sensitivity of G to s at equilibrium is (1+n*t)/(1+t), between 1 and n. Thus root error of b relative can contribute up to n*b to the normalized residual, before modulus power and caller arithmetic errors. | New explicit n<=50 amplification; 256 epsilon total bound missing. |
| ltb_mono:route_p_properties:1 | At beta=0, Py sqrt(C)=sqrt(Py^2*C)=symmetric M. Relative product error is e_Py/Py+e_C/(2C)+e_sqrt, while the other formula has its own product/sqrt path error. Add, rather than assume cancellation. | Still missing sqrt/path enclosure. |
| ltb_mono:route_p_properties:2 | M=Py(a+sqrt(a^2+C)), a=beta/2. dM/d beta=Py(1+a/sqrt(a^2+C))/2>0. Exact gap from beta=0 is Py[a+a^2/(sqrt(a^2+C)+sqrt(C))]>Py*a for a>0. | New positive gap; total rounding enclosure missing. |
| ltb_mono:route_p_properties:3 | The conjugate product equals Py^2 C exactly. If the two computed moments have relative errors b_plus,b_minus, product error is at most abs(b_plus)+abs(b_minus)+abs(b_plus*b_minus)+u times the corresponding factors. Reference Py/C evaluation adds independent errors. | Still missing the component error budgets for 512 epsilon. |
| plate_clamped:properties:1 | Need min over sampled alpha and integer m of K(z(q),q)-6.97, minus numerical error. Neither a printed approximate minimum nor a passing inequality provides an enclosed positive gap. | Still missing independent root/minimum enclosure. |
| plate_clamped:properties:2 | For the same mode, q=m*pi/(2alpha), clamped z>h=pi/2 gives K(z,q)-K(h,q)=4(z^2-h^2)(z^2+h^2+2q^2)/(pi^2*q^2)>0. This proves exact separation modewise; certifying the selected minima needs root and comparison errors. | New exact positive gap; total bound missing. |
| plate_clamped:properties:3 | Independent budget: let x=alpha/m and h=rounded pi/2, pi_T=2h exactly. Relative to exact x, the reference square needs at most 5 rounded factors. In the alternate path x_hat needs 1, q=h/x_hat needs 2, q^2 needs 5, h^2+q^2 needs 6, denominator pi_T*q needs 3, quotient needs 10, square needs 21. Hence difference/simple <=(gamma(21)+gamma(5))/(1-gamma(5)); including rounded subtraction and RHS gives less than 16 epsilon for epsilon<=2^-23. | Agrees with the repaired sufficient 16 epsilon envelope; it is not claimed minimal. |
| plate_clamped:properties:4 | Returned m is chosen from integral float candidates; floor and unit increments on these sampled magnitudes are exact. f32-to-f64 conversion is exact and floor(m)=m, giving zero error in the integer predicate. | Agrees: 0. |
| plate_clamped:properties:5 | If the continuous optimum has local curvature K'', spacing delta(m/alpha)=1/alpha gives nearest-mode excess at most sup(K'')/(8alpha^2). At alpha=1000 the curvature, global branch choice, limiting coefficient and numerical errors must be enclosed before comparison with 6.98 or the square value. | New curvature coefficient; total bound missing. |
| plate_clamped:extreme_aspect_ratios_terminate:1 | Same continuous-minimum calculation at alpha=10000 needs sup(K'')/(8*10^8), plus global minimum and computed-root error. The extra m>=alpha/0.7 condition is a separate candidate-range check, not a spectral enclosure. | Still no certified decimal window. |
| plate_free:properties:1 | For determinant D(K,alpha,nu)=0, dK/dalpha=-D_alpha/D_K. Need the branch derivative negative and adjacent exact gaps larger than both f64-root and final caller-rounding errors at all sampled alphas. | Still no branch/error enclosures. |
| plate_free:properties:2 | Exact gap is K-alpha^-2. A root bracket beginning above alpha^-2 does not prove that physical gap or that final rounding preserves it; need enclosed determinant signs, D_K, and final-rounding margin. | Still missing spectral plus numerical gap. |
| plate_free:properties:3 | Releasing an edge enlarges the admissible space, giving exact nonincrease by minimization of bending energy. Strict sampled separation needs an independently enclosed positive simple-minus-free gap and both evaluation errors. | Still missing strict numerical separation. |
| plate_free:properties:4 | For q=pi/(2alpha), expand the free determinant after removal of its vanishing common powers of q. If K=K0+c*q^2+..., K0=6(1-nu)/pi^2, the remainder requires a coefficient and tail bound uniform for nu=0,0.3,0.5. At alpha=1e6, q^2=pi^2/(4*10^12); this small argument alone does not certify the 5% window or root branch. | Still missing coefficient/tail/root enclosure. |

## Comparison result

Six previously supported sites agree: two Euler binary-scaling identities,
two alignment commutations, the clamped-plate 16 epsilon sufficient envelope,
and the clamped integer-mode predicate. The other 61 sites remain without a
certified total numerical bound. Every differing partial estimate is identified
in the comparison column above; in particular, secant small-load error, both
Johnson difference quotients, all four alignment endpoint asymptotics, the
nearest-integer foundation error, the fixed-end and deflection series, and the
implicit-root sensitivities are recalculated rather than inherited.

This does not prescribe any new test tolerance. No fixture, implementation,
assertion, generated inventory or old derivation is changed. F4-T stays OPEN B.
A subsequent repair can use these partial estimates but must prove the remaining
floating, branch and root contributions independently before closing it.
