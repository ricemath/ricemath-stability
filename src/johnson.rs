//! The Johnson parabola for an inelastic column, tangent to the Euler curve, and the
//! Rankine-Gordon formula.
//!
//! The parabola `sigma = sy (1 - (lambda / lambda_t)^2 / 2)` meets the Euler stress
//! `pi^2 E / lambda^2` with the same value `sy / 2` and the same slope at the transition
//! slenderness `lambda_t = pi sqrt(2 E / sy)`. Rankine-Gordon is
//! `1 / sigma = 1 / sy + 1 / sigma_euler`. The functions are unit-neutral.
//!
//! Operation order (the fixtures were measured with it):
//!
//! ```text
//! johnson_transition:  pi * sqrt(2 * e) / sqrt(yield_stress)
//! johnson_stress:      lt = pi * sqrt(2 * e) / sqrt(yield_stress)
//!     slenderness <= lt:  t = slenderness / lt;  yield_stress * (1 - 0.5 * t * t)
//!     else:               q = pi / slenderness;  q * q * e
//! rankine_stress:      q = slenderness / pi;  yield_stress / (1 + yield_stress / e * q * q)
//! ```
//!
//! A transition slenderness that is not finite in the type (for example above the largest
//! `f32`) gives `NotFinite` before the Johnson branch is chosen.
//!
//! Ramberg-Osgood uses `strain = sigma / E + 0.002 (sigma / sigma_02)^n`.
//! Operation order: `a = 0.002 * n`; tangent modulus is
//! `E / (1 + a * (E / sigma_02) * pow(sigma / sigma_02, n - 1))`.
//! At zero stress return `E` before forming ratios. For buckling, `q = pi / lambda`,
//! `target = q * q`, `hi = min(target * E, sigma_02 * pow(target / a, 1 / n))`.
//! Bisect `sigma / E + a * pow(sigma / sigma_02, n) - target` on `[0, hi]`.
//! Powers use libm double precision, then round to `T`; other operations use `T`.
//! Nonfinite tangent denominators, targets or upper bounds give `NotFinite`.

use crate::error::{Error, check_finite, check_nonnegative, check_positive, finite, invalid};
use crate::float::Float;

/// Tells you the slenderness where two column rules meet. Below it the column fails by yielding. Above it the column bends sideways.
///
/// The slenderness `lambda_t = pi sqrt(2 E / sy)` where the Johnson parabola meets the Euler
/// curve.
///
/// At this slenderness both formulas give `sy / 2` and the same slope. `yield_stress` is the
/// yield stress `sy` and `e` the modulus of elasticity. The value is
/// `pi * sqrt(2 * e) / sqrt(yield_stress)`, so `2 * e / yield_stress` is not formed.
///
/// Inputs: `yield_stress` finite and > 0, then `e` finite and > 0.
///
/// # Usage
///
/// Use to locate the dimensionless slenderness where the Johnson parabola joins
/// the Euler curve; use [`johnson_stress`] for the stress itself.
/// `yield_stress` and `e` (elastic modulus) must be finite and positive, with the
/// same stress units. Do not mix Pa and `MPa` or substitute a length for the result.
/// Use `f64` if the transition calculation overflows `f32`; it returns `NotFinite`.
///
/// # Errors
///
/// `InvalidInput` `"yield_stress"` or `"e"` when the value is not finite and > 0; `NotFinite`
/// when `lambda_t` overflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_stability::{johnson_stress, johnson_transition};
/// let sy = 250.0_f64;
/// let lt = johnson_transition(sy, 200_000.0).unwrap();
/// let s = johnson_stress(sy, 200_000.0, lt).unwrap();
/// assert!((s - sy / 2.0).abs() <= 8.0 * f64::EPSILON * sy);
/// ```
///
/// # How it fits
///
/// Use it with [`johnson_stress`], which switches rule at this slenderness. [`crate::euler_slenderness`] is a close relative. Method: [Johnson's parabolic formula](https://en.wikipedia.org/wiki/Johnson%27s_parabolic_formula).
///
/// # See also
///
/// - [`johnson_stress`]: stress on either side of the transition.
/// - [`crate::euler_slenderness`]: slenderness at a target Euler stress.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/johnson.md#johnson_transition`.
/// - Johnson (missing), the parabolic column formula (as cited in textbooks): see-also; locator missing; not read.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: see-also; locator missing; not read.
/// - Status: complete.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::johnson_transition;
/// assert!(johnson_transition(250.0_f32, 200_000.0).is_ok());
/// ```
pub fn johnson_transition<T: Float>(yield_stress: T, e: T) -> Result<T, Error> {
    check_positive("yield_stress", yield_stress)?;
    check_positive("e", e)?;
    let direct = T::PI * (T::TWO * e).sqrt() / yield_stress.sqrt();
    if direct.is_finite() {
        return finite(direct);
    }
    // 2 * e or the numerator overflowed: divide the square roots first.
    finite(T::PI * T::TWO.sqrt() * (e.sqrt() / yield_stress.sqrt()))
}

/// Tells you the failure stress of a column of a given slenderness, for short and long columns with one rule. Use it when a column may yield before it bends.
///
/// The Johnson compressive stress: the parabola `sy (1 - (lambda / lambda_t)^2 / 2)` up to
/// `lambda_t`, and the Euler stress `pi^2 E / lambda^2` above it.
///
/// `yield_stress` is `sy`, `e` the modulus, `slenderness` the ratio `lambda = L_eff / r`.
/// At zero slenderness the stress is `yield_stress`. At `lambda_t` the stress is `sy / 2`.
///
/// Inputs, in order: `yield_stress` finite and > 0, `e` finite and > 0, `slenderness` finite
/// and >= 0.
///
/// # Usage
///
/// Use for the Johnson parabola with its Euler continuation; use [`rankine_stress`]
/// for the Rankine-Gordon relation instead. This formula supplies no design factors.
/// `yield_stress` and `e` (elastic modulus) must be finite and positive, in the same
/// stress units; the result uses those units. `slenderness = L_eff / r` is finite,
/// dimensionless and nonnegative. Zero returns the yield stress.
/// Do not mix stress units. The transition is checked even on the Euler branch;
/// use `f64` if its calculation overflows `f32`.
///
/// # Errors
///
/// `InvalidInput` `"yield_stress"`, `"e"` or `"slenderness"` when the value breaks the rule
/// above; `NotFinite` when the transition slenderness or the stress overflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_stability::johnson_stress;
/// // Yield stress and modulus in MPa; slenderness is dimensionless.
/// let stress = johnson_stress(250.0_f64, 200_000.0, 80.0).unwrap();
/// assert!(stress > 0.0 && stress < 250.0);
/// ```
///
/// # How it fits
///
/// [`johnson_transition`] gives the switch point. [`rankine_stress`] is another rule for the same task. [`crate::euler_stress`] is the rule for slim columns alone. Method: [Johnson's parabolic formula](https://en.wikipedia.org/wiki/Johnson%27s_parabolic_formula), joined to the Euler curve.
///
/// # See also
///
/// - [`johnson_transition`]: transition slenderness.
/// - [`rankine_stress`]: Rankine-Gordon combination.
/// - [`crate::euler_stress`]: purely elastic stress.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/johnson.md#johnson_stress`.
/// - Johnson (missing), the parabolic column formula (as cited in textbooks): see-also; locator missing; not read.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: see-also; locator missing; not read.
/// - Status: complete.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::johnson_stress;
/// assert!(johnson_stress(250.0_f32, 200_000.0, 50.0).is_ok());
/// ```
pub fn johnson_stress<T: Float>(yield_stress: T, e: T, slenderness: T) -> Result<T, Error> {
    check_positive("yield_stress", yield_stress)?;
    check_positive("e", e)?;
    check_nonnegative("slenderness", slenderness)?;
    let lt = finite(T::PI * (T::TWO * e).sqrt() / yield_stress.sqrt())?;
    if slenderness <= lt {
        let t = slenderness / lt;
        finite(yield_stress * (T::ONE - T::HALF * t * t))
    } else {
        let q = T::PI / slenderness;
        finite(q * q * e)
    }
}

/// Tells you the failure stress of a column by a second rule. This rule blends yielding and sideways bending in one smooth curve.
///
/// The Rankine-Gordon stress `sy / (1 + sy lambda^2 / (pi^2 E))`.
///
/// This is `1 / sy + 1 / sigma_euler` inverted, with `sigma_euler = pi^2 E / lambda^2`.
/// `yield_stress` is `sy`, `e` the modulus, `slenderness` the ratio `lambda = L_eff / r`.
/// For `lambda > 0` the value is below both `sy` and the Euler stress, and at `lambda = 0` it
/// equals `sy`.
///
/// Inputs, in order: `yield_stress` finite and > 0, `e` finite and > 0, `slenderness` finite
/// and >= 0.
///
/// # Usage
///
/// Use for the Rankine-Gordon combination of yield and Euler stresses; use
/// [`johnson_stress`] for a parabola joined to the Euler curve instead.
/// `yield_stress` and `e` (elastic modulus) must be finite and positive, in the same
/// stress units; the result uses those units. `slenderness = L_eff / r` must be
/// finite, dimensionless and nonnegative. Zero returns the yield stress.
/// Do not pass a length as slenderness or mix stress units.
///
/// # Errors
///
/// `InvalidInput` `"yield_stress"`, `"e"` or `"slenderness"` when the value breaks the rule
/// above; `NotFinite` when the stress overflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_stability::euler_stress;
/// use ricemath_stability::rankine_stress;
/// let s = rankine_stress(250.0_f64, 200_000.0, 100.0).unwrap();
/// let se = euler_stress(200_000.0_f64, 100.0).unwrap();
/// assert!(s < 250.0 && s < se);
/// ```
///
/// # How it fits
///
/// Use it in place of [`johnson_stress`] when you want one smooth formula with no switch point. [`crate::euler_stress`] gives its second limit. Method: the Rankine-Gordon formula (see [buckling](https://en.wikipedia.org/wiki/Buckling)).
///
/// # See also
///
/// - [`johnson_stress`]: parabola with Euler continuation.
/// - [`crate::euler_stress`]: purely elastic stress.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/johnson.md#rankine_stress`.
/// - Johnson (missing), the parabolic column formula (as cited in textbooks): see-also; locator missing; not read.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: see-also; locator missing; not read.
/// - Status: complete.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::rankine_stress;
/// assert!(rankine_stress(250.0_f32, 200_000.0, 50.0).is_ok());
/// ```
pub fn rankine_stress<T: Float>(yield_stress: T, e: T, slenderness: T) -> Result<T, Error> {
    check_positive("yield_stress", yield_stress)?;
    check_positive("e", e)?;
    check_nonnegative("slenderness", slenderness)?;
    let q = slenderness / T::PI;
    finite(yield_stress / (T::ONE + yield_stress / e * q * q))
}

fn curve_inputs<T: Float>(e: T, sigma_02: T, n: T) -> Result<(), Error> {
    check_positive("e", e)?;
    check_positive("sigma_02", sigma_02)?;
    check_finite("n", n)?;
    if n <= T::ONE {
        return Err(invalid("n", "must be finite and greater than 1"));
    }
    Ok(())
}

fn power<T: Float>(base: T, exponent: T) -> T {
    T::from_f64(libm::pow(base.to_f64(), exponent.to_f64()))
}

/// Tangent modulus of the caller's Ramberg-Osgood curve.
///
/// `e` and `sigma_02` are finite and positive; `n` is finite and greater than one;
/// `sigma` is finite and nonnegative. Units must be consistent.
///
/// `e`, `sigma_02`, `sigma` and the returned modulus use the same stress units. `sigma_02` is the
/// 0.2 percent proof stress of the supplied curve; the exponent `n` is dimensionless.
///
/// # Usage
///
/// Call it to get `E_t` at a known stress `sigma`. It equals `e` at zero stress and falls as the
/// stress rises.
///
/// # Errors
///
/// Returns `InvalidInput` naming the first invalid argument, or `NotFinite`
/// when the denominator is not representable in the input type.
///
/// # Examples
///
/// ```
/// use ricemath_stability::johnson::tangent_modulus;
/// assert_eq!(tangent_modulus(200_000.0_f64, 250.0, 5.0, 0.0).unwrap(), 200_000.0);
/// ```
///
/// # See also
///
/// - [`tangent_modulus_stress`]: the buckling stress that uses this modulus.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/johnson.md#tangent_modulus`.
/// - Ramberg and Osgood (1943), the stress-strain curve (Ramberg and Osgood): see-also; locator missing; not read.
/// - Status: complete.
///
/// # Arithmetic
/// Mixed evaluation: ordinary operations are evaluated in `T`; the power step uses f64 evaluation through `libm` and is converted to `T`, so the returned value is the last rounded result in `T`.
/// # Example in `f32`
/// ```
/// use ricemath_stability::johnson::tangent_modulus;
/// assert!(tangent_modulus(200_000.0_f32, 250.0, 10.0, 100.0).is_ok());
/// ```
pub fn tangent_modulus<T: Float>(e: T, sigma_02: T, n: T, sigma: T) -> Result<T, Error> {
    curve_inputs(e, sigma_02, n)?;
    check_nonnegative("sigma", sigma)?;
    if sigma == T::ZERO {
        return Ok(e);
    }
    let a = T::from_f64(0.002) * n;
    let denominator = finite(T::ONE + a * (e / sigma_02) * power(sigma / sigma_02, n - T::ONE))?;
    finite(e / denominator)
}

/// Unique tangent modulus buckling stress `sigma = pi^2 E_t(sigma) / lambda^2`.
///
/// `e` and `sigma_02` are finite and positive; `n` is finite and greater than one;
/// `slenderness` is finite and positive. The increasing root equation has one root.
///
/// `e`, `sigma_02` and the returned stress use the same stress units. `sigma_02` is the
/// 0.2 percent proof stress of the supplied curve; `n` and `slenderness = L_eff/r` are dimensionless.
///
/// # Usage
///
/// Call it for the inelastic buckling stress of a column with a Ramberg-Osgood material curve.
///
/// # Errors
///
/// Returns `InvalidInput` naming the first invalid argument, `NotFinite` for a
/// nonfinite target or upper bound, and `NotConverged` if bisection fails.
///
/// # Examples
///
/// ```
/// use ricemath_stability::johnson::tangent_modulus_stress;
/// let s = tangent_modulus_stress(200_000.0_f64, 250.0, 5.0, 100.0).unwrap();
/// assert!(s > 0.0 && s < ricemath_stability::euler_stress(200_000.0, 100.0).unwrap());
/// ```
///
/// # See also
///
/// - [`tangent_modulus`]: the modulus at a given stress.
/// - [`crate::euler_stress`]: the elastic limit of this stress.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/johnson.md#tangent_modulus_stress`.
/// - Ramberg and Osgood (1943), the stress-strain curve (Ramberg and Osgood): see-also; locator missing; not read.
/// - Status: complete.
///
/// # Arithmetic
/// Mixed evaluation: ordinary operations are evaluated in `T`; the power step uses f64 evaluation through `libm` and is converted to `T`, so the returned value is the last rounded result in `T`.
/// # Example in `f32`
/// ```
/// use ricemath_stability::johnson::tangent_modulus_stress;
/// assert!(tangent_modulus_stress(200_000.0_f32, 250.0, 10.0, 50.0).is_ok());
/// ```
pub fn tangent_modulus_stress<T: Float>(
    e: T,
    sigma_02: T,
    n: T,
    slenderness: T,
) -> Result<T, Error> {
    curve_inputs(e, sigma_02, n)?;
    check_positive("slenderness", slenderness)?;
    let a = T::from_f64(0.002) * n;
    let q = T::PI / slenderness;
    let target = finite(q * q)?;
    let hi = finite((target * e).min(sigma_02 * power(target / a, T::ONE / n)))?;
    crate::solve::bisect(
        |sigma| sigma / e + a * power(sigma / sigma_02, n) - target,
        T::ZERO,
        hi,
    )
}

// ---- uncertainty (`_u`, `_propagate`) -------------------------------------------------------
use crate::uncertain::{
    Covariance, Measured, Propagated, Unavailable, Uncertain, UncertainError, near_seam,
    positive_warning, range_warning, seam_result,
};

const PI: f64 = core::f64::consts::PI;
const PI2: f64 = PI * PI;

fn johnson_transition_uncertainty<T: Float>(
    values: [T; 2],
    deviations: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
    full_gradient: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let names = ["yield_stress", "e"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [sy, e] = values;
    let value = johnson_transition(sy, e)?;
    let [sy, e] = values.map(Float::to_f64);
    let lt = PI * libm::sqrt(2.0 * e / sy);
    covariance.finish(
        value,
        [-lt / (2.0 * sy), lt / (2.0 * e)],
        positive_warning(values, deviations, names),
        full_gradient,
    )
}

fn johnson_stress_uncertainty<T: Float>(
    values: [T; 3],
    deviations: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
    full_gradient: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let names = ["yield_stress", "e", "slenderness"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [sy_t, e_t, l_t] = values;
    let value = johnson_stress(sy_t, e_t, l_t)?;
    let [sy, e, l] = values.map(Float::to_f64);
    let [u_sy, u_e, u_l] = deviations;
    let lt = PI * libm::sqrt(2.0 * e / sy);
    let parabola = [
        1.0 - sy * l * l / (2.0 * PI2 * e),
        sy * sy * l * l / (4.0 * PI2 * e * e),
        -sy * sy * l / (2.0 * PI2 * e),
    ];
    let euler = [0.0, PI2 / (l * l), -2.0 * PI2 * e / (l * l * l)];
    let warning = positive_warning([sy_t, e_t], [u_sy, u_e], ["yield_stress", "e"])
        .or_else(|| range_warning([l_t], [u_l], ["slenderness"], [(0.0, f64::INFINITY, false)]));
    if near_seam(&covariance, l - lt, [lt / (2.0 * sy), -lt / (2.0 * e), 1.0]) {
        if euler.iter().any(|g| !g.is_finite()) {
            return Err(UncertainError::Unavailable(Unavailable {
                reason: "slenderness: the Euler side has no finite slope at slenderness 0",
            }));
        }
        // Step of the output across the seam, where the two formulas meet.
        let step = (sy - sy * sy * lt * lt / (4.0 * PI2 * e) - PI2 * e / (lt * lt)).abs();
        return seam_result(
            &covariance,
            value,
            [parabola, euler],
            step,
            0.0,
            "slenderness",
            full_gradient,
        );
    }
    let gradient = if l <= lt { parabola } else { euler };
    covariance.finish(value, gradient, warning, full_gradient)
}

fn rankine_stress_uncertainty<T: Float>(
    values: [T; 3],
    deviations: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
    full_gradient: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let names = ["yield_stress", "e", "slenderness"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [sy_t, e_t, l_t] = values;
    let value = rankine_stress(sy_t, e_t, l_t)?;
    let [sy, e, l] = values.map(Float::to_f64);
    let [u_sy, u_e, u_l] = deviations;
    let d = 1.0 + sy * l * l / (PI2 * e);
    let d2 = d * d;
    let warning = positive_warning([sy_t, e_t], [u_sy, u_e], ["yield_stress", "e"])
        .or_else(|| range_warning([l_t], [u_l], ["slenderness"], [(0.0, f64::INFINITY, false)]));
    covariance.finish(
        value,
        [
            1.0 / d2,
            sy * sy * l * l / (PI2 * e * e * d2),
            -2.0 * sy * sy * l / (PI2 * e * d2),
        ],
        warning,
        full_gradient,
    )
}

fn tangent_modulus_uncertainty<T: Float>(
    values: [T; 4],
    deviations: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
    full_gradient: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let names = ["e", "sigma_02", "n", "sigma"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [e_t, proof_t, n_t, stress_t] = values;
    let value = tangent_modulus(e_t, proof_t, n_t, stress_t)?;
    let [e, proof, n, stress] = values.map(Float::to_f64);
    let [u_e, u_proof, u_n, u_stress] = deviations;
    let warning =
        positive_warning([e_t, proof_t], [u_e, u_proof], ["e", "sigma_02"]).or_else(|| {
            range_warning(
                [n_t, stress_t],
                [u_n, u_stress],
                ["n", "sigma"],
                [(1.0, f64::INFINITY, false), (0.0, f64::INFINITY, false)],
            )
        });
    let gradient = if stress == 0.0 {
        // B = 0 here: the slope in sigma is 0 for n > 2, finite for n = 2, infinite for n < 2.
        let slope = if n > 2.0 {
            0.0
        } else if n < 2.0 {
            if u_stress > T::ZERO || full_gradient {
                return Err(UncertainError::Unavailable(Unavailable {
                    reason: "sigma: the slope in sigma is infinite at sigma = 0 for n < 2",
                }));
            }
            0.0
        } else {
            -e * e * 0.004 / (proof * proof)
        };
        [1.0, 0.0, 0.0, slope]
    } else {
        let q = stress / proof;
        let b = 0.002 * n * (e / proof) * libm::pow(q, n - 1.0);
        let d2 = (1.0 + b) * (1.0 + b);
        [
            1.0 / d2,
            e * n * b / (proof * d2),
            -e * b * (1.0 / n + libm::log(q)) / d2,
            -e * (n - 1.0) * b / (stress * d2),
        ]
    };
    covariance.finish(value, gradient, warning, full_gradient)
}

/// First-order uncertainty for [`johnson_transition`].
///
/// # Usage
/// Stresses share one unit; the standard deviation has that unit. One `Measured` argument for each real input, in the plain argument order.
/// A two-standard-deviation interval that leaves the input range gives the `near_limit` warning
/// that names the input; the nominal value must lie inside the range, as in the plain call.
/// # Errors
/// Plain input errors, invalid standard deviations, or a nonfinite derivative.
/// # References
///
/// Same method as `johnson_transition`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives and covariance use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`johnson_transition`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::{johnson::johnson_transition_u, uncertain::Measured};
/// assert!(johnson_transition_u(Measured::exact(250.0_f32), Measured::exact(200_000.0)).is_ok());
/// ```
pub fn johnson_transition_u<T: Float>(
    yield_stress: Measured<T>,
    e: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    johnson_transition_uncertainty(
        [yield_stress.value(), e.value()],
        [yield_stress.std_dev(), e.std_dev()],
        None,
        false,
    )
    .map(|r| r.output)
}

/// First-order uncertainty for [`johnson_transition`] with the full gradient.
///
/// # Usage
/// Takes arrays of values and standard deviations in the plain argument order and an optional
/// correlation matrix (identity when `None`). The gradient holds the partial derivative of every
/// input, also of an exact input.
/// # Errors
/// A matrix that is not symmetric, has a diagonal other than 1 or is not positive semidefinite;
/// plain input errors; invalid standard deviations; a nonfinite derivative.
/// # References
///
/// Same method as `johnson_transition`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`johnson_transition`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::johnson::johnson_transition_propagate;
/// assert!(johnson_transition_propagate([250.0_f32, 200_000.0], [0.0; 2], None).is_ok());
/// ```
pub fn johnson_transition_propagate<T: Float>(
    values: [T; 2],
    deviations: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    johnson_transition_uncertainty(values, deviations, correlation, true)
}

/// First-order uncertainty for [`johnson_stress`].
///
/// # Usage
/// Stresses share one unit; slenderness is dimensionless. At the transition slenderness the formula changes from parabola to Euler with no step, so a nominal point within two standard deviations of it gives the `near_limit` warning with the larger of the two one-sided standard deviations. One `Measured` argument for each real input, in the plain argument order.
/// A two-standard-deviation interval that leaves the input range gives the `near_limit` warning
/// that names the input; the nominal value must lie inside the range, as in the plain call.
/// # Errors
/// Plain input errors, invalid standard deviations, or a nonfinite derivative.
/// # References
///
/// Same method as `johnson_stress`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives and covariance use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`johnson_stress`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::{johnson::johnson_stress_u, uncertain::Measured};
/// assert!(johnson_stress_u(Measured::exact(250.0_f32), Measured::exact(200_000.0), Measured::exact(50.0)).is_ok());
/// ```
pub fn johnson_stress_u<T: Float>(
    yield_stress: Measured<T>,
    e: Measured<T>,
    slenderness: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    johnson_stress_uncertainty(
        [yield_stress.value(), e.value(), slenderness.value()],
        [yield_stress.std_dev(), e.std_dev(), slenderness.std_dev()],
        None,
        false,
    )
    .map(|r| r.output)
}

/// First-order uncertainty for [`johnson_stress`] with the full gradient.
///
/// # Usage
/// Takes arrays of values and standard deviations in the plain argument order and an optional
/// correlation matrix (identity when `None`). The gradient holds the partial derivative of every
/// input, also of an exact input.
/// # Errors
/// A matrix that is not symmetric, has a diagonal other than 1 or is not positive semidefinite;
/// plain input errors; invalid standard deviations; a nonfinite derivative.
/// # References
///
/// Same method as `johnson_stress`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`johnson_stress`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::johnson::johnson_stress_propagate;
/// assert!(johnson_stress_propagate([250.0_f32, 200_000.0, 50.0], [0.0; 3], None).is_ok());
/// ```
pub fn johnson_stress_propagate<T: Float>(
    values: [T; 3],
    deviations: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    johnson_stress_uncertainty(values, deviations, correlation, true)
}

/// First-order uncertainty for [`rankine_stress`].
///
/// # Usage
/// Stresses share one unit; slenderness is dimensionless. One `Measured` argument for each real input, in the plain argument order.
/// A two-standard-deviation interval that leaves the input range gives the `near_limit` warning
/// that names the input; the nominal value must lie inside the range, as in the plain call.
/// # Errors
/// Plain input errors, invalid standard deviations, or a nonfinite derivative.
/// # References
///
/// Same method as `rankine_stress`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives and covariance use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`rankine_stress`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::{johnson::rankine_stress_u, uncertain::Measured};
/// assert!(rankine_stress_u(Measured::exact(250.0_f32), Measured::exact(200_000.0), Measured::exact(50.0)).is_ok());
/// ```
pub fn rankine_stress_u<T: Float>(
    yield_stress: Measured<T>,
    e: Measured<T>,
    slenderness: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    rankine_stress_uncertainty(
        [yield_stress.value(), e.value(), slenderness.value()],
        [yield_stress.std_dev(), e.std_dev(), slenderness.std_dev()],
        None,
        false,
    )
    .map(|r| r.output)
}

/// First-order uncertainty for [`rankine_stress`] with the full gradient.
///
/// # Usage
/// Takes arrays of values and standard deviations in the plain argument order and an optional
/// correlation matrix (identity when `None`). The gradient holds the partial derivative of every
/// input, also of an exact input.
/// # Errors
/// A matrix that is not symmetric, has a diagonal other than 1 or is not positive semidefinite;
/// plain input errors; invalid standard deviations; a nonfinite derivative.
/// # References
///
/// Same method as `rankine_stress`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`rankine_stress`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::johnson::rankine_stress_propagate;
/// assert!(rankine_stress_propagate([250.0_f32, 200_000.0, 50.0], [0.0; 3], None).is_ok());
/// ```
pub fn rankine_stress_propagate<T: Float>(
    values: [T; 3],
    deviations: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    rankine_stress_uncertainty(values, deviations, correlation, true)
}

/// First-order uncertainty for [`tangent_modulus`].
///
/// # Usage
/// Stresses share one unit; `n` is dimensionless. At `sigma = 0` with `n < 2` the slope in `sigma` is infinite: the call is unavailable when `sigma` has a standard deviation. One `Measured` argument for each real input, in the plain argument order.
/// A two-standard-deviation interval that leaves the input range gives the `near_limit` warning
/// that names the input; the nominal value must lie inside the range, as in the plain call.
/// # Errors
/// Plain input errors, invalid standard deviations, or a nonfinite derivative.
/// # References
///
/// Same method as `tangent_modulus`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives and covariance use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`tangent_modulus`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::{johnson::tangent_modulus_u, uncertain::Measured};
/// assert!(tangent_modulus_u(Measured::exact(200_000.0_f32), Measured::exact(250.0), Measured::exact(10.0), Measured::exact(100.0)).is_ok());
/// ```
pub fn tangent_modulus_u<T: Float>(
    e: Measured<T>,
    sigma_02: Measured<T>,
    n: Measured<T>,
    sigma: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    tangent_modulus_uncertainty(
        [e.value(), sigma_02.value(), n.value(), sigma.value()],
        [
            e.std_dev(),
            sigma_02.std_dev(),
            n.std_dev(),
            sigma.std_dev(),
        ],
        None,
        false,
    )
    .map(|r| r.output)
}

/// First-order uncertainty for [`tangent_modulus`] with the full gradient.
///
/// # Usage
/// Takes arrays of values and standard deviations in the plain argument order and an optional
/// correlation matrix (identity when `None`). The gradient holds the partial derivative of every
/// input, also of an exact input.
/// # Errors
/// A matrix that is not symmetric, has a diagonal other than 1 or is not positive semidefinite;
/// plain input errors; invalid standard deviations; a nonfinite derivative.
/// # References
///
/// Same method as `tangent_modulus`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`tangent_modulus`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::johnson::tangent_modulus_propagate;
/// assert!(tangent_modulus_propagate([200_000.0_f32, 250.0, 10.0, 100.0], [0.0; 4], None).is_ok());
/// ```
pub fn tangent_modulus_propagate<T: Float>(
    values: [T; 4],
    deviations: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    tangent_modulus_uncertainty(values, deviations, correlation, true)
}

fn tangent_modulus_stress_uncertainty<T: Float>(
    values: [T; 4],
    deviations: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
    full_gradient: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let names = ["e", "sigma_02", "n", "slenderness"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [e_t, proof_t, n_t, l_t] = values;
    let value = tangent_modulus_stress(e_t, proof_t, n_t, l_t)?;
    let [e, proof, n, l] = values.map(Float::to_f64);
    let [u_e, u_proof, u_n, u_l] = deviations;
    let warning =
        positive_warning([e_t, proof_t], [u_e, u_proof], ["e", "sigma_02"]).or_else(|| {
            range_warning(
                [n_t, l_t],
                [u_n, u_l],
                ["n", "slenderness"],
                [(1.0, f64::INFINITY, false), (0.0, f64::INFINITY, false)],
            )
        });
    // Implicit derivative of F(s; e, s02, n, l) = s/e + 0.002 n (s/s02)^n - (pi/l)^2 = 0:
    // ds/dx = -F_x / F_s, taken at the root s (the value, not the loop).
    let s = value.to_f64();
    let r = s / proof;
    let rn = libm::pow(r, n);
    let p = 0.002 * n * rn;
    let f_s = 1.0 / e + n * p / s;
    let f_x = [
        -s / (e * e),
        -n * p / proof,
        0.002 * rn + p * libm::log(r),
        2.0 * PI2 / (l * l * l),
    ];
    covariance.finish(value, f_x.map(|f| -f / f_s), warning, full_gradient)
}

/// First-order uncertainty for [`tangent_modulus_stress`].
///
/// # Usage
/// Stresses share one unit; `n` and `slenderness` are dimensionless. The root is smooth in every
/// input: the derivative is the implicit derivative of the equation that is solved, not of the
/// bisection loop. One `Measured` argument for each real input, in the plain argument order.
/// A two-standard-deviation interval that leaves the input range gives the `near_limit` warning
/// that names the input; the nominal value must lie inside the range, as in the plain call.
/// # Errors
/// Plain input errors, invalid standard deviations, or a nonfinite derivative.
/// # References
///
/// Same method as `tangent_modulus_stress`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives and covariance use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`tangent_modulus_stress`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::{johnson::tangent_modulus_stress_u, uncertain::Measured};
/// assert!(tangent_modulus_stress_u(Measured::exact(200_000.0_f32), Measured::exact(250.0), Measured::exact(10.0), Measured::exact(50.0)).is_ok());
/// ```
pub fn tangent_modulus_stress_u<T: Float>(
    e: Measured<T>,
    sigma_02: Measured<T>,
    n: Measured<T>,
    slenderness: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    tangent_modulus_stress_uncertainty(
        [e.value(), sigma_02.value(), n.value(), slenderness.value()],
        [
            e.std_dev(),
            sigma_02.std_dev(),
            n.std_dev(),
            slenderness.std_dev(),
        ],
        None,
        false,
    )
    .map(|r| r.output)
}

/// First-order uncertainty for [`tangent_modulus_stress`] with the full gradient.
///
/// # Usage
/// Takes arrays of values and standard deviations in the plain argument order and an optional
/// correlation matrix (identity when `None`). The gradient holds the partial derivative of every
/// input, also of an exact input.
/// # Errors
/// A matrix that is not symmetric, has a diagonal other than 1 or is not positive semidefinite;
/// plain input errors; invalid standard deviations; a nonfinite derivative.
/// # References
///
/// Same method as `tangent_modulus_stress`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`tangent_modulus_stress`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::johnson::tangent_modulus_stress_propagate;
/// assert!(tangent_modulus_stress_propagate([200_000.0_f32, 250.0, 10.0, 50.0], [0.0; 4], None).is_ok());
/// ```
pub fn tangent_modulus_stress_propagate<T: Float>(
    values: [T; 4],
    deviations: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    tangent_modulus_stress_uncertainty(values, deviations, correlation, true)
}

#[rustfmt::skip]
#[path = "generated/johnson.rs"]
mod forms;
pub use forms::*;
