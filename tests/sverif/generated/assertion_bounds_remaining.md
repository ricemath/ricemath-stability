# Remaining nine suites (F4-T)

## foundation:foundation_properties_and_input_errors:2

- Kind: property
- Statement: P(k_f=1e6) >= P(k_f=1e5), all other inputs fixed.
- Bound in the test: `high >= low`
- Estimate: Each mode has P_m=A m^2+B k_f/m^2 with B>0; the minimum is nondecreasing in k_f. No caller-arithmetic error enclosure separating the two computed minima was found; no eps coefficient is assigned. No series is truncated.
- Result: no estimate found

## foundation:foundation_properties_and_input_errors:3

- Kind: property
- Statement: P(L=1e8) >= 2 sqrt(k_f E I), allowing relative rounding slack 1e-12.
- Bound in the test: `long >= limit * (1.0 - 1e-12)`
- Estimate: AM-GM gives P_m>=2 sqrt(k_f E I). This exact lower bound does not bound the downward rounding of the evaluated minimum or the separately evaluated limit. No certified f64-epsilon budget for the 1e-12 slack was found. No truncation occurs in this inequality.
- Result: no estimate found

## foundation:foundation_properties_and_input_errors:4

- Kind: truncation
- Statement: P(L)/(2 sqrt(k_f E I)) tends to 1 as L grows; here L=1e8.
- Bound in the test: `(long - limit).abs() / limit < 1e-7`
- Estimate: Writing t=m/m_star gives P_m/P_cont-1=(t-1/t)^2/2. An adjacent integer has |m-m_star|<=1, giving an O(m_star^-2) discrete-mode error. This supplies the truncation form, but not a certified floating enclosure for m_star, the selected mode and the computed f64 limit; no total epsilon budget was found.
- Result: no estimate found

## stepped_column:properties:1

- Kind: root residual
- Statement: For identical segments the characteristic root equals the Euler load of length 2(l1+l2).
- Bound in the test: `(factor - uniform).abs() <= f(16.0) * T::EPSILON * uniform`
- Estimate: Equal segment properties reduce the characteristic equation to cos(k(l1+l2))=0. The load error from a phase residual needs |dF/dload| bounded away from zero and enclosures for sin, cos and sqrt. No such caller-type residual-to-load enclosure was found. Bisection to adjacent floats is an iteration stopping rule, not a 16-epsilon root-error proof.
- Result: no estimate found

## stepped_column:properties:2

- Kind: property
- Statement: Increasing either segment inertia increases the first elastic load factor.
- Bound in the test: `stiff_base > base && stiff_top > base`
- Estimate: The Rayleigh quotient increases when either positive bending stiffness increases. No floating error enclosure proving separation of the sampled computed roots was found. Root iteration and transcendental errors need bounds in epsilon of T.
- Result: no estimate found

## secant_unequal:rows_and_properties:8

- Kind: property
- Statement: At fixed positive ecc_b, stress is nondecreasing as ecc_a/ecc_b rises from -1 to 1.
- Bound in the test: `stress >= previous`
- Estimate: For the moment field the maximum stress is nondecreasing in the end-moment ratio. The active maximum can switch between an end and an interior point; no floating enclosure across that switch was found. No numerical epsilon budget is assigned.
- Result: no estimate found

## secant_unequal:rows_and_properties:9

- Kind: root residual
- Statement: The inverse of the forward unequal-end stress recovers sigma, for both f32 and f64.
- Bound in the test: `(back - sigma).abs() <= T::from_f64(32.0) * T::EPSILON * sigma`
- Estimate: A residual r in the forward/inverse relation produces load error bounded locally by |r|/min|dF/dsigma|. Neither a uniform derivative lower bound nor a total caller-type forward and bisection residual enclosure was found for this grid. Thus 32 eps (f32 eps for f32) is not independently certified.
- Result: no estimate found

## beamcolumn_fixed:properties:3

- Kind: property
- Statement: Each fixed-end amplification is finite and strictly increasing on the sampled loads.
- Bound in the test: `value.is_finite() && value > previous, "p={p}"`
- Estimate: The positive-load amplification grows toward its pole at p=4. No rounding enclosure separating successive computed values, including transcendental evaluation, was found. There is no finite-difference truncation in this order test.
- Result: no estimate found

## beamcolumn_fixed:properties:4

- Kind: property
- Statement: The amplification at 4-2 eps exceeds the last sampled value at p=3.9999.
- Bound in the test: `f(T::from_u32(4) - T::TWO * T::EPSILON).unwrap() > previous`
- Estimate: The exact factor diverges at p=4. A floating argument near the pole requires an enclosure for the distance from the pole and the trig evaluation; none was found in epsilon of T.
- Result: no estimate found

## beamcolumn_fixed:properties:5

- Kind: truncation
- Statement: Fixed uniform end amplification is 1 + pi^2 p/60 + O(p^2) at p=1e-6.
- Bound in the test: `(end(p).unwrap() - first).abs() <= remainder`
- Estimate: Expanding the stated sine formula gives 1+u^2/15+2u^4/315+O(u^6), u^2=pi^2 p/4. The leading omitted term is pi^4 p^2/2520. No certified tail enclosure plus the caller-type sqrt, sine and series-evaluation rounding budget was found for p=1e-6; the existing p^2/20+4 eps total is not certified.
- Result: no estimate found

## beamcolumn_deflection:properties:2

- Kind: property
- Statement: Each deflection amplification is finite and strictly increasing on the sampled loads.
- Bound in the test: `value.is_finite() && value > previous`
- Estimate: The exact deflection functions grow toward their first pole. No error enclosure separates each pair of sampled computed values in epsilon of T; no derivative approximation is used.
- Result: no estimate found

## beamcolumn_deflection:properties:3

- Kind: property
- Statement: The amplification at limit-2 eps exceeds its value at 0.999 times the limit.
- Bound in the test: `f(T::from_f64(limit) - T::TWO * T::EPSILON).unwrap() > previous`
- Estimate: The functions diverge at their pinned or fixed limit. No caller-type enclosure of the pole distance and the transcendental evaluation was found for limit-2 eps.
- Result: no estimate found

## beamcolumn_deflection:properties:4

- Kind: truncation
- Statement: With z=pi^2 p/4, deflection amplification is 1+c z+O(z^2), c=61/150,2/5,1/10,1/10 respectively, at p=1e-4.
- Bound in the test: `(f(p).unwrap() - (T::ONE + coefficient * z)).abs() <= z * z + T::from_u32(4) * T::EPSILON`
- Estimate: Taylor expansion of the printed formulas gives the first omitted z^2 terms: 277 z^2/1680 for pinned uniform, 17 z^2/105 for pinned point, and 17 z^2/1680 for either fixed case. No combined higher-tail and rounding enclosure was found for the implemented normalized series and cos division. Thus z^2+4 eps is not independently certified; eps must be that of T, including f32.
- Result: no estimate found

## tangent_modulus:properties:2

- Kind: property
- Statement: Buckling stress is positive and strictly decreases with slenderness for each sampled exponent.
- Bound in the test: `stress > T::ZERO && stress < previous`
- Estimate: The exact positive equilibrium root decreases with slenderness because its left side increases with stress while pi^2/lambda^2 decreases. No enclosure separating successive computed roots was found. Bisection termination alone does not bound the evaluated nonlinear residual in caller-type epsilon.
- Result: no estimate found

## tangent_modulus:properties:3

- Kind: property
- Statement: Tangent-modulus buckling stress is at most the elastic Euler stress.
- Bound in the test: `stress <= euler_stress(e, lambda).unwrap()`
- Estimate: E_t<=E implies the exact root lies below Euler. No bound for the difference of the two rounded quantities at the smallest nonlinear correction was found in epsilon of T.
- Result: no estimate found

## tangent_modulus:properties:4

- Kind: root residual
- Statement: The returned stress satisfies sigma=(pi/lambda)^2 E_t(sigma), in the caller type.
- Bound in the test: `(stress - q * q * et).abs() <= T::from_f64(256.0) * T::EPSILON * stress`
- Estimate: The equilibrium residual includes a power-law tangent modulus. A last-bit bisection interval does not by itself enclose the separately evaluated modulus, and its stress sensitivity grows with exponent n. No combined exponent-sensitive residual enclosure justifying 256 eps of T was found.
- Result: no estimate found

## ltb_mono:route_p_properties:1

- Kind: property
- Statement: At beta_x=0 the monosymmetric moment equals the doubly symmetric moment with k=kw=1.
- Bound in the test: `(zero - plain).abs() <= 16.0 * f64::EPSILON * plain`
- Estimate: Algebraically Py sqrt(C)=the symmetric moment. The two implementations use different product, sqrt and hypot paths; no common error enclosure for these libm evaluations was found. Hence the 16 f64-epsilon budget is not certified.
- Result: no estimate found

## ltb_mono:route_p_properties:2

- Kind: property
- Statement: Positive beta_x increases the critical moment above its beta_x=0 value.
- Bound in the test: `plus > zero`
- Estimate: For C>0, a+sqrt(a^2+C) grows with a=beta_x/2. No computed-value separation enclosure including sqrt rounding was found; no series truncation is involved.
- Result: no estimate found

## ltb_mono:route_p_properties:3

- Kind: property
- Statement: M(beta_x) M(-beta_x)=Py^2 C, C=Cw/Iy+GJ/Py.
- Bound in the test: `(plus * minus - p * p * c).abs() <= 512.0 * f64::EPSILON * (plus * minus).abs()`
- Estimate: The conjugate identity (sqrt(a^2+C)+a)(sqrt(a^2+C)-a)=C proves the exact product. The test computes Py independently using pi.powi(2)/(l*l), whereas the implementation uses (pi/l)^2. A full product-error enclosure must cover both paths and sqrt; no certified 512 f64-epsilon budget was found.
- Result: no estimate found

## plate_clamped:properties:1

- Kind: property
- Statement: Clamped plate coefficient k is at least 6.97 at the sampled aspect ratios.
- Bound in the test: `k >= T::from_f64(6.97)`
- Estimate: The rounded decimal 6.97 is not a certified minimum of the transcendental Levy root. No enclosed global minimum or caller-type root-error margin was found; no numeric minimum is invented.
- Result: no estimate found

## plate_clamped:properties:2

- Kind: property
- Statement: Clamped plate coefficient exceeds the simply supported coefficient.
- Bound in the test: `k > simple`
- Estimate: Restricting the admissible displacement field raises the elastic eigenvalue. No numerical separation enclosure for the two computed coefficients was found in epsilon of T.
- Result: no estimate found

## plate_clamped:properties:3

- Kind: property
- Statement: Replacing the clamped root by pi/2 gives (alpha/m+m/alpha)^2, the simply supported coefficient for the selected m.
- Bound in the test: `(v * v - simple).abs() <= T::from_f64(16.0) * T::EPSILON * simple`
- Estimate: Put x=alpha/m in exact arithmetic and h=rounded pi/2. The constants obey PI=2h exactly in f32 and f64, so pi cancels algebraically. For positive normal arithmetic set u=eps/2 and gamma_n=n*u/(1-n*u). The reference computes (x+1/x)^2: two independent ratio divisions have error at most u, their positive sum at most gamma_2, and its square at most gamma_5. The alternative rounds x (one operation), then q=h/x (two accumulated), q*q (five), h*h (one), their positive sum (at most six), and denominator PI*q (at most three). Division gives at most gamma_10, and the final square at most gamma_21. Binary factors of two are exact. Thus relative to rounded simple the difference is at most (gamma_21+gamma_5)/(1-gamma_5). For eps<=2^-23 this is less than 16 eps, including the final subtraction and rounding of the bound products. No shared rounding cancellation between the independently evaluated reciprocal ratios is assumed. No transcendental evaluation, root residual or truncation enters this identity; all sampled intermediates are normal. The former 32 eps * simple bound is tightened by two to this 16 eps envelope, with eps of T, including f32.
- Result: as tight as the estimate

## plate_clamped:properties:4

- Kind: property
- Statement: The selected half-wave number m is a positive integer exactly representable in T.
- Bound in the test: `m >= T::ONE && m.floor().to_f64().to_bits() == m.to_f64().to_bits()`
- Estimate: The candidate scan starts at max(1,floor(alpha/0.7)) and advances by exact unit increments while adjacent integers are representable; unrepresentable candidates return NotConverged. Interval narrowing also selects integer candidates. For these successful sampled calls floor(m)=m, m>=1; conversion f32 to f64 is exact. Error is 0 eps of T; there is no truncation term. The existing predicate has zero slack.
- Result: as tight as the estimate

## plate_clamped:properties:5

- Kind: truncation
- Statement: At alpha=1000 the clamped coefficient is below the square-plate coefficient and below 6.98.
- Bound in the test: `long < square && long < T::from_f64(6.98)`
- Estimate: The long-plate coefficient is the minimum over a continuous wavelength with discrete spacing O(1/alpha). Its local discrete-minimum correction is O(alpha^-2) when the continuous minimum is nondegenerate. No enclosed minimizer, curvature or caller-type root error was found to certify the decimal 6.98 at alpha=1000.
- Result: no estimate found

## plate_clamped:extreme_aspect_ratios_terminate:1

- Kind: property
- Statement: At alpha=10000 the clamped coefficient is in (6.97,6.98) and m>=10000/0.7.
- Bound in the test: `(6.97..6.98).contains(&k) && m >= 10_000.0 / 0.7`
- Estimate: The candidate policy in the spec starts near alpha/0.7, but it does not certify the decimals 6.97 and 6.98 as global spectral bounds. No enclosed minimum and rounding margin was found for alpha=10000. Termination does not establish numerical accuracy.
- Result: no estimate found

## plate_free:properties:1

- Kind: property
- Statement: For each sampled Poisson ratio the free-edge coefficient strictly decreases as alpha grows.
- Bound in the test: `k < previous, "k falls with alpha: alpha={a}, nu={}, k={}, previous={}", nu.to_f64(), k.to_f64(), previous.to_f64()`
- Estimate: Monotonicity requires the first Levy eigenvalue branch as alpha varies. No branch-wide derivative enclosure and no separation bound for computed roots was found in epsilon of T.
- Result: no estimate found

## plate_free:properties:2

- Kind: property
- Statement: The free-edge coefficient exceeds 1/alpha^2.
- Bound in the test: `k > T::ONE / (alpha * alpha)`
- Estimate: The root search begins above 1/alpha^2, but a bracket policy is not an independent spectral proof or a rounding margin. No total f64-root plus caller-type final-rounding enclosure was found.
- Result: no estimate found

## plate_free:properties:3

- Kind: property
- Statement: The free-edge coefficient is below the simply supported coefficient.
- Bound in the test: `k < plate_k_compression(alpha).unwrap()[0]`
- Estimate: Releasing an edge reduces the exact elastic eigenvalue. No error enclosure separating the two numerical coefficients was found. The free-edge residual uses f64 even for f32, so a total bound must also include the final rounding in f32 epsilon.
- Result: no estimate found

## plate_free:properties:4

- Kind: truncation
- Statement: The free-edge coefficient tends to 6(1-nu)/pi^2 at large alpha; alpha=1e6 stands for the limit.
- Bound in the test: `(long.to_f64() - limit).abs() < 0.05 * limit`
- Estimate: The small-q determinant expansion motivates 6(1-nu)/pi^2 as alpha tends to infinity. No remainder enclosure of that expansion at alpha=1e6, combined with the f64 root residual and final caller-type rounding, was found. The 0.05 relative slack has no independently supported total estimate here.
- Result: no estimate found


## Second-batch interpretation

The remaining 108 records count macro sites (not runtime loop iterations), including text and count checks. Their bound field retains the complete normalized macro arguments, including diagnostic text, so the predicate and its symbolic bound can be checked exactly. The first 108 records and first-batch review sections are preserved.

No estimate found means the partial mathematical analysis does not certify a total rounding/truncation budget; the historical tolerance is retained and the keyed F4-T obligation remains open. No tolerance is inferred from a passing run or from the fixture mirror for a different property input. eps always belongs to the caller type.

## secant_unequal:rows_and_properties:3

Route X data-row bound: the triangle inequality gives |y-x| <= |y-o| + |o-x| <= k eps scale + |o-x|. The first term is the k-column bound of the matching input-type row; the second is the observed difference of the independent references. This does not assert an independent X-to-O accuracy budget. The test evaluates the displayed expression in f64 after converting the result, using the epsilon of the original caller type.

## beamcolumn_fixed:replay:3

Route X data-row bound: the triangle inequality gives |y-x| <= |y-o| + |o-x| <= k eps scale + |o-x|. The first term is the k-column bound of the matching input-type row; the second is the observed difference of the independent references. This does not assert an independent X-to-O accuracy budget. The test evaluates the displayed expression in f64 after converting the result, using the epsilon of the original caller type.

## beamcolumn_deflection:replay:3

Route X data-row bound: the triangle inequality gives |y-x| <= |y-o| + |o-x| <= k eps scale + |o-x|. The first term is the k-column bound of the matching input-type row; the second is the observed difference of the independent references. This does not assert an independent X-to-O accuracy budget. The test evaluates the displayed expression in f64 after converting the result, using the epsilon of the original caller type.

## tangent_modulus:replay:6

Route X data-row bound: the triangle inequality gives |y-x| <= |y-o| + |o-x| <= k eps scale + |o-x|. The first term is the k-column bound of the matching input-type row; the second is the observed difference of the independent references. This does not assert an independent X-to-O accuracy budget. The test evaluates the displayed expression in f64 after converting the result, using the epsilon of the original caller type.

## ltb_mono:replay:3

Route X data-row bound: the triangle inequality gives |y-x| <= |y-o| + |o-x| <= k eps scale + |o-x|. The first term is the k-column bound of the matching input-type row; the second is the observed difference of the independent references. This does not assert an independent X-to-O accuracy budget. The test evaluates the displayed expression in f64 after converting the result, using the epsilon of the original caller type.

## plate_clamped:replay:7

Route X data-row bound: the triangle inequality gives |y-x| <= |y-o| + |o-x| <= k eps scale + |o-x|. The first term is the k-column bound of the matching input-type row; the second is the observed difference of the independent references. This does not assert an independent X-to-O accuracy budget. The test evaluates the displayed expression in f64 after converting the result, using the epsilon of the original caller type.

## plate_free:replay:7

Route X data-row bound: the triangle inequality gives |y-x| <= |y-o| + |o-x| <= k eps scale + |o-x|. The first term is the k-column bound of the matching input-type row; the second is the observed difference of the independent references. This does not assert an independent X-to-O accuracy budget. The test evaluates the displayed expression in f64 after converting the result, using the epsilon of the original caller type.
