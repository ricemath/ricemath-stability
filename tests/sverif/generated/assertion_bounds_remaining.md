# Remaining nine suites (F4-T)

## foundation:foundation_properties_and_input_errors:2

- Kind: property
- Statement: P(k_f=1e6) >= P(k_f=1e5), all other inputs fixed.
- Bound in the test: `high >= low`
- Estimate: No rounding or truncation estimate is recorded for this bound in the spec validation text or the source; none is invented here.
- Result: no estimate found

## foundation:foundation_properties_and_input_errors:3

- Kind: property
- Statement: P(L=1e8) >= 2 sqrt(k_f E I), allowing relative rounding slack 1e-12.
- Bound in the test: `long >= limit * (1.0 - 1e-12)`
- Estimate: No rounding or truncation estimate is recorded for this bound in the spec validation text or the source; none is invented here.
- Result: no estimate found

## foundation:foundation_properties_and_input_errors:4

- Kind: truncation
- Statement: P(L)/(2 sqrt(k_f E I)) tends to 1 as L grows; here L=1e8.
- Bound in the test: `(long - limit).abs() / limit < 1e-7`
- Estimate: No rounding or truncation estimate is recorded for this bound in the spec validation text or the source; none is invented here.
- Result: no estimate found

## stepped_column:properties:1

- Kind: root residual
- Statement: For identical segments the characteristic root equals the Euler load of length 2(l1+l2).
- Bound in the test: `(factor - uniform).abs() <= f(16.0) * T::EPSILON * uniform`
- Estimate: No rounding or truncation estimate is recorded for this bound in the spec validation text or the source; none is invented here.
- Result: no estimate found

## stepped_column:properties:2

- Kind: property
- Statement: Increasing either segment inertia increases the first elastic load factor.
- Bound in the test: `stiff_base > base && stiff_top > base`
- Estimate: No rounding or truncation estimate is recorded for this bound in the spec validation text or the source; none is invented here.
- Result: no estimate found

## secant_unequal:rows_and_properties:8

- Kind: property
- Statement: At fixed positive ecc_b, stress is nondecreasing as ecc_a/ecc_b rises from -1 to 1.
- Bound in the test: `stress >= previous`
- Estimate: No rounding or truncation estimate is recorded for this bound in the spec validation text or the source; none is invented here.
- Result: no estimate found

## secant_unequal:rows_and_properties:9

- Kind: root residual
- Statement: The inverse of the forward unequal-end stress recovers sigma, for both f32 and f64.
- Bound in the test: `(back - sigma).abs() <= T::from_f64(32.0) * T::EPSILON * sigma`
- Estimate: No rounding or truncation estimate is recorded for this bound in the spec validation text or the source; none is invented here.
- Result: no estimate found

## beamcolumn_fixed:properties:3

- Kind: property
- Statement: Each fixed-end amplification is finite and strictly increasing on the sampled loads.
- Bound in the test: `value.is_finite() && value > previous, "p={p}"`
- Estimate: No rounding or truncation estimate is recorded for this bound in the spec validation text or the source; none is invented here.
- Result: no estimate found

## beamcolumn_fixed:properties:4

- Kind: property
- Statement: The amplification at 4-2 eps exceeds the last sampled value at p=3.9999.
- Bound in the test: `f(T::from_u32(4) - T::TWO * T::EPSILON).unwrap() > previous`
- Estimate: No rounding or truncation estimate is recorded for this bound in the spec validation text or the source; none is invented here.
- Result: no estimate found

## beamcolumn_fixed:properties:5

- Kind: truncation
- Statement: Fixed uniform end amplification is 1 + pi^2 p/60 + O(p^2) at p=1e-6.
- Bound in the test: `(end(p).unwrap() - first).abs() <= remainder`
- Estimate: No rounding or truncation estimate is recorded for this bound in the spec validation text or the source; none is invented here.
- Result: no estimate found

## beamcolumn_deflection:properties:2

- Kind: property
- Statement: Each deflection amplification is finite and strictly increasing on the sampled loads.
- Bound in the test: `value.is_finite() && value > previous`
- Estimate: No rounding or truncation estimate is recorded for this bound in the spec validation text or the source; none is invented here.
- Result: no estimate found

## beamcolumn_deflection:properties:3

- Kind: property
- Statement: The amplification at limit-2 eps exceeds its value at 0.999 times the limit.
- Bound in the test: `f(T::from_f64(limit) - T::TWO * T::EPSILON).unwrap() > previous`
- Estimate: No rounding or truncation estimate is recorded for this bound in the spec validation text or the source; none is invented here.
- Result: no estimate found

## beamcolumn_deflection:properties:4

- Kind: truncation
- Statement: With z=pi^2 p/4, deflection amplification is 1+c z+O(z^2), c=61/150,2/5,1/10,1/10 respectively, at p=1e-4.
- Bound in the test: `(f(p).unwrap() - (T::ONE + coefficient * z)).abs() <= z * z + T::from_u32(4) * T::EPSILON`
- Estimate: No rounding or truncation estimate is recorded for this bound in the spec validation text or the source; none is invented here.
- Result: no estimate found

## tangent_modulus:properties:2

- Kind: property
- Statement: Buckling stress is positive and strictly decreases with slenderness for each sampled exponent.
- Bound in the test: `stress > T::ZERO && stress < previous`
- Estimate: No rounding or truncation estimate is recorded for this bound in the spec validation text or the source; none is invented here.
- Result: no estimate found

## tangent_modulus:properties:3

- Kind: property
- Statement: Tangent-modulus buckling stress is at most the elastic Euler stress.
- Bound in the test: `stress <= euler_stress(e, lambda).unwrap()`
- Estimate: No rounding or truncation estimate is recorded for this bound in the spec validation text or the source; none is invented here.
- Result: no estimate found

## tangent_modulus:properties:4

- Kind: root residual
- Statement: The returned stress satisfies sigma=(pi/lambda)^2 E_t(sigma), in the caller type.
- Bound in the test: `(stress - q * q * et).abs() <= T::from_f64(256.0) * T::EPSILON * stress`
- Estimate: No rounding or truncation estimate is recorded for this bound in the spec validation text or the source; none is invented here.
- Result: no estimate found

## ltb_mono:route_p_properties:1

- Kind: property
- Statement: At beta_x=0 the monosymmetric moment equals the doubly symmetric moment with k=kw=1.
- Bound in the test: `(zero - plain).abs() <= 16.0 * f64::EPSILON * plain`
- Estimate: No rounding or truncation estimate is recorded for this bound in the spec validation text or the source; none is invented here.
- Result: no estimate found

## ltb_mono:route_p_properties:2

- Kind: property
- Statement: Positive beta_x increases the critical moment above its beta_x=0 value.
- Bound in the test: `plus > zero`
- Estimate: No rounding or truncation estimate is recorded for this bound in the spec validation text or the source; none is invented here.
- Result: no estimate found

## ltb_mono:route_p_properties:3

- Kind: property
- Statement: M(beta_x) M(-beta_x)=Py^2 C, C=Cw/Iy+GJ/Py.
- Bound in the test: `(plus * minus - p * p * c).abs() <= 512.0 * f64::EPSILON * (plus * minus).abs()`
- Estimate: No rounding or truncation estimate is recorded for this bound in the spec validation text or the source; none is invented here.
- Result: no estimate found

## plate_clamped:properties:1

- Kind: property
- Statement: Clamped plate coefficient k is at least 6.97 at the sampled aspect ratios.
- Bound in the test: `k >= T::from_f64(6.97)`
- Estimate: No rounding or truncation estimate is recorded for this bound in the spec validation text or the source; none is invented here.
- Result: no estimate found

## plate_clamped:properties:2

- Kind: property
- Statement: Clamped plate coefficient exceeds the simply supported coefficient.
- Bound in the test: `k > simple`
- Estimate: No rounding or truncation estimate is recorded for this bound in the spec validation text or the source; none is invented here.
- Result: no estimate found

## plate_clamped:properties:3

- Kind: property
- Statement: Replacing the clamped root by pi/2 gives (alpha/m+m/alpha)^2, the simply supported coefficient for the selected m.
- Bound in the test: `(v * v - simple).abs() <= T::from_f64(16.0) * T::EPSILON * simple`
- Estimate: Put x=alpha/m, h=rounded pi/2, and use the same rounded x on both paths. The constants obey PI=2h exactly in f32 and f64, so pi cancels algebraically. For positive normal arithmetic set u=eps/2 and gamma_n=n*u/(1-n*u). The reference computes (x+1/x)^2 with relative error bounded by gamma_5. The alternative computes q=h/x (one rounding), q*q (three accumulated), h*h (one), their positive sum (at most four), division by PI*q (at most seven including q and product), then the final square (at most fifteen). Binary factors of two are exact. Thus, relative to the rounded reference simple, the difference is at most (gamma_15+gamma_5)/(1-gamma_5). For eps<=2^-23 this is less than 16 eps; the final subtraction and positive bound products still fit within that envelope. The shared x rounding cancels in the identity. No transcendental evaluation, root residual or truncation term enters this identity. All sampled intermediates are normal. The former bound was 32 eps * simple; it is tightened by a factor of two to this 16 eps envelope, with eps of T (including f32).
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
- Estimate: No rounding or truncation estimate is recorded for this bound in the spec validation text or the source; none is invented here.
- Result: no estimate found

## plate_clamped:extreme_aspect_ratios_terminate:1

- Kind: property
- Statement: At alpha=10000 the clamped coefficient is in (6.97,6.98) and m>=10000/0.7.
- Bound in the test: `(6.97..6.98).contains(&k) && m >= 10_000.0 / 0.7`
- Estimate: No rounding or truncation estimate is recorded for this bound in the spec validation text or the source; none is invented here.
- Result: no estimate found

## plate_free:properties:1

- Kind: property
- Statement: For each sampled Poisson ratio the free-edge coefficient strictly decreases as alpha grows.
- Bound in the test: `k < previous, "k falls with alpha: alpha={a}, nu={}, k={}, previous={}", nu.to_f64(), k.to_f64(), previous.to_f64()`
- Estimate: No rounding or truncation estimate is recorded for this bound in the spec validation text or the source; none is invented here.
- Result: no estimate found

## plate_free:properties:2

- Kind: property
- Statement: The free-edge coefficient exceeds 1/alpha^2.
- Bound in the test: `k > T::ONE / (alpha * alpha)`
- Estimate: No rounding or truncation estimate is recorded for this bound in the spec validation text or the source; none is invented here.
- Result: no estimate found

## plate_free:properties:3

- Kind: property
- Statement: The free-edge coefficient is below the simply supported coefficient.
- Bound in the test: `k < plate_k_compression(alpha).unwrap()[0]`
- Estimate: No rounding or truncation estimate is recorded for this bound in the spec validation text or the source; none is invented here.
- Result: no estimate found

## plate_free:properties:4

- Kind: truncation
- Statement: The free-edge coefficient tends to 6(1-nu)/pi^2 at large alpha; alpha=1e6 stands for the limit.
- Bound in the test: `(long.to_f64() - limit).abs() < 0.05 * limit`
- Estimate: No rounding or truncation estimate is recorded for this bound in the spec validation text or the source; none is invented here.
- Result: no estimate found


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
