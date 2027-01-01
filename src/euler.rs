//! Euler buckling of an ideal elastic column: the critical load, the critical stress and the
//! slenderness at which the Euler stress reaches a given stress.
//!
//! Design point D6 (`PLAN.md`). For a straight, prismatic, linear elastic column with an
//! axial load, the smallest load at which a bent shape is in equilibrium is
//!
//! ```text
//! P_cr = pi^2 E I / L_eff^2        sigma_cr = P_cr / A = pi^2 E / lambda^2,  lambda = L_eff / r
//! ```
//!
//! with `L_eff = K L` the effective length (the distance between the points of zero moment of
//! the buckled shape; the alignment chart row gives `K` for frames) and `r = sqrt(I / A)` the
//! radius of gyration. The functions are unit-neutral: give every value in one consistent unit
//! system. Operation order (the fixtures were measured with it): `q = pi / l_eff`,
//! `p = q * q * e * i`; `q = pi / slenderness`, `sigma = q * q * e`;
//! `lambda = pi * (sqrt(e) / sqrt(stress))` (no overflow of `e / stress`).
//! For a pinned column on a Winkler foundation, `P(m) = q*q*e*i*m*m +
//! k_f*l*l/(m*m*pi*pi)`, with `q = pi/l`; choose `m0 = max(1, floor((l/pi) *
//! sqrt(sqrt(k_f) / sqrt(e*i))))` and `m1 = m0 + 1`, then compare `P(m1)` and
//! `P(m0)` (ties keep `m0`).

use crate::error::{Error, check_nonnegative, check_positive, finite};
use crate::float::Float;

/// Tells you the force at which a long, thin, straight column starts to bend sideways. You need it when you check that a column is not too slim for its load.
///
/// The Euler critical load `pi^2 E I / L_eff^2` of an ideal elastic column.
///
/// `e` is the modulus of elasticity, `i` the second moment of area about the axis of bending,
/// `l_eff` the effective length `K L`.
///
/// # Usage
///
/// Use for the elastic critical force when the second moment of area and effective
/// length are known. Use [`euler_stress`] when slenderness is known instead.
/// `e` is a stress, `i` has units of length to the fourth power, and `l_eff = K L`
/// is a length; all must be finite and positive. The result is a force.
/// Use consistent units and pass effective length, not the unmodified span.
/// Prefer `f64` if `f32` cannot represent the calculation; overflow gives `NotFinite`.
///
/// # Errors
///
/// `InvalidInput` `"e"`, `"i"` or `"l_eff"` when the value is not finite and > 0; `NotFinite`
/// when the load overflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_stability::euler_load;
/// // E = 200 GPa, I = 8e-6 m^4, L = 4 m (pinned ends): P = pi^2 * 1.6e6 / 16 = 986.96 kN.
/// let p = euler_load(200e9_f64, 8e-6, 4.0).unwrap();
/// assert!((p - 986_960.440_108_935_8).abs() < 1e-6);
/// ```
///
/// # How it fits
///
/// Call [`crate::k_braced`] or [`crate::k_sway`] first when the column is part of a frame, and pass `K` times the length as `l_eff`. Use [`euler_stress`] when you know the slenderness and not the section. The bending inputs of [`crate::torsional_load`] and the flexural-torsional functions come from this load. Method: [Euler's critical load](https://en.wikipedia.org/wiki/Euler%27s_critical_load).
///
/// # See also
///
/// - [`euler_stress`]: critical stress from slenderness.
/// - [`crate::k_braced`]: effective length factor for a braced frame.
/// - [`crate::k_sway`]: effective length factor for a sway frame.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/euler.md#euler_load`.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: see-also; locator missing; not read.
/// - Euler (1744), the elastic column (1744; as cited in textbooks): see-also; locator missing; not read.
/// - Status: complete.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::euler_load;
/// assert!(euler_load(200e9_f32, 8e-6, 4.0).is_ok());
/// ```
pub fn euler_load<T: Float>(e: T, i: T, l_eff: T) -> Result<T, Error> {
    check_positive("e", e)?;
    check_positive("i", i)?;
    check_positive("l_eff", l_eff)?;
    let q = T::PI / l_eff;
    finite(q * q * e * i)
}

/// Smallest positive load factor of a two-segment fixed-free elastic column.
///
/// Segment 1 starts at the fixed base; segment 2 ends at the free top. Their lengths are
/// `l1`, `l2`, inertias `i1`, `i2`, and compressive forces `lambda*n1`, `lambda*n2`.
/// The same equation describes a symmetric pinned column with middle length `2*l1`
/// and two end parts of length `l2`.
///
/// # Usage
///
/// Use for a stepped section or a load at the step: `n1 = top load + step load`,
/// `n2 = top load`. All seven inputs must be finite and positive, in consistent units.
/// The dimensionless result multiplies both reference forces. With
/// `k_j = sqrt(lambda*n_j/(e*i_j))` and `r = k1/k2`, solve
/// `n1*cos(k1*l1)*cos(k2*l2) - n2*r*sin(k1*l1)*sin(k2*l2) = 0`.
/// Before either phase reaches pi/2, the tangent product increases strictly, so
/// bisection on that interval selects the first root.
///
/// # Errors
///
/// `InvalidInput` names the first input that is not finite and positive.
/// `NotFinite` indicates an unrepresentable intermediate or result; `NotConverged`
/// indicates that rounding prevented a valid bracket or root search.
///
/// # Examples
///
/// ```
/// use ricemath_stability::euler::{euler_load, stepped_column_factor};
/// let factor = stepped_column_factor(200.0_f64, 3.0, 1.0, 1.0, 3.0, 2.0, 1.0).unwrap();
/// let uniform = euler_load(200.0_f64, 3.0, 6.0).unwrap();
/// assert!((factor - uniform).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`euler_load`]: uniform column with a specified effective length.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/euler.md#stepped_column_factor`.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: see-also; locator missing; not read.
/// - Status: complete.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::euler::stepped_column_factor;
/// assert!(stepped_column_factor(200.0_f32, 3.0, 1.0, 1.0, 3.0, 2.0, 1.0).is_ok());
/// ```
pub fn stepped_column_factor<T: Float>(
    e: T,
    i1: T,
    l1: T,
    n1: T,
    i2: T,
    l2: T,
    n2: T,
) -> Result<T, Error> {
    for (name, value) in [
        ("e", e),
        ("i1", i1),
        ("l1", l1),
        ("n1", n1),
        ("i2", i2),
        ("l2", l2),
        ("n2", n2),
    ] {
        check_positive(name, value)?;
    }
    let q1 = T::FRAC_PI_2 / l1;
    let q2 = T::FRAC_PI_2 / l2;
    let hi = finite((q1 * q1 * e * i1 / n1).min(q2 * q2 * e * i2 / n2))?;
    let r = finite(((n1 * i2) / (n2 * i1)).sqrt())?;
    finite(crate::solve::bisect(
        |value| {
            let a = (value * n1 / (e * i1)).sqrt() * l1;
            let b = (value * n2 / (e * i2)).sqrt() * l2;
            n2 * r * a.sin() * b.sin() - n1 * a.cos() * b.cos()
        },
        T::ZERO,
        hi,
    )?)
}

/// Critical load and integer half-wave number of a pinned column on a Winkler foundation.
///
/// `k_f` is foundation force per length per deflection. The result is `[P_cr, m]`, with `m`
/// represented as a float. For `k_f = 0`, this gives the Euler load and one half wave.
///
/// `e` is stress, `i` length to the fourth power, `l` length, and `k_f` force per length squared.
/// `e`, `i`, and `l` must be finite and positive; `k_f` finite and nonnegative.
/// Use consistent units; the output load has force units and `m` is dimensionless.
///
/// # Usage
///
/// Call it for a column of length `l` that rests on a continuous elastic support. Read `m` as the
/// number of half waves of the buckled shape.
///
/// # Errors
///
/// `InvalidInput` names `e`, `i`, `l` or `k_f` when that input is outside its domain; `NotFinite`
/// when the selected load overflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_stability::euler::euler_load_foundation;
/// let [p, m] = euler_load_foundation(200e9_f64, 8e-6, 4.0, 0.0).unwrap();
/// assert!((p - 986_960.440_108_935_8).abs() < 1e-6);
/// assert_eq!(m, 1.0);
/// ```
///
/// # See also
///
/// - [`euler_load`]: the column without a foundation.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/euler.md#euler_load_foundation`.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: see-also; locator missing; not read.
/// - Status: complete.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::euler::euler_load_foundation;
/// assert!(euler_load_foundation(200e9_f32, 8e-6, 4.0, 1e6).is_ok());
/// ```
pub fn euler_load_foundation<T: Float>(e: T, i: T, l: T, k_f: T) -> Result<[T; 2], Error> {
    check_positive("e", e)?;
    check_positive("i", i)?;
    check_positive("l", l)?;
    check_nonnegative("k_f", k_f)?;
    let q = T::PI / l;
    let base = q * q * e * i;
    if k_f == T::ZERO {
        return Ok([finite(base)?, T::ONE]);
    }
    let root_ei = e.sqrt() * i.sqrt();
    let m_star = (l / T::PI) * (k_f.sqrt() / root_ei).sqrt();
    let m0 = m_star.floor().max(T::ONE);
    let m1 = m0 + T::ONE;
    let p0 = base * m0 * m0 + k_f * l * l / (m0 * m0 * T::PI * T::PI);
    let p1 = base * m1 * m1 + k_f * l * l / (m1 * m1 * T::PI * T::PI);
    if p1 < p0 {
        Ok([finite(p1)?, m1])
    } else {
        Ok([finite(p0)?, m0])
    }
}

/// Tells you the stress at which a column of a given slenderness starts to bend sideways. Use it when you know the slenderness and not the section.
///
/// The Euler critical stress `pi^2 E / lambda^2` for the slenderness `lambda = L_eff / r`.
///
/// # Usage
///
/// Use for the elastic critical stress from slenderness; use [`euler_load`] for
/// critical force or [`euler_slenderness`] to invert this relation.
/// `e` is the elastic modulus in stress units; `slenderness = L_eff / r` is
/// dimensionless. Both must be finite and positive; the result has the units of `e`.
/// Do not pass a length as slenderness or use zero slenderness.
/// Prefer `f64` if `f32` cannot represent the calculation; overflow gives `NotFinite`.
///
/// # Errors
///
/// `InvalidInput` `"e"` or `"slenderness"` when the value is not finite and > 0; `NotFinite`
/// when the stress overflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_stability::euler_stress;
/// // E = 200 000 MPa, lambda = 100: 197.39 MPa.
/// let s = euler_stress(200_000.0_f64, 100.0).unwrap();
/// assert!((s - 197.392_088_021_787_2).abs() < 1e-11);
/// ```
///
/// # How it fits
///
/// Use [`euler_load`] when you know the section, and [`euler_slenderness`] for the reverse. The average stress that [`crate::secant_max_stress`] accepts stays below this stress. Method: [Euler's critical load](https://en.wikipedia.org/wiki/Euler%27s_critical_load), divided by the area.
///
/// # See also
///
/// - [`euler_load`]: critical force from section properties.
/// - [`euler_slenderness`]: inverse relation.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/euler.md#euler_stress`.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: see-also; locator missing; not read.
/// - Status: complete.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::euler_stress;
/// assert!(euler_stress(200e9_f32, 100.0).is_ok());
/// ```
pub fn euler_stress<T: Float>(e: T, slenderness: T) -> Result<T, Error> {
    check_positive("e", e)?;
    check_positive("slenderness", slenderness)?;
    let q = T::PI / slenderness;
    finite(q * q * e)
}

/// Tells you how slim a column may be before a given stress makes it bend sideways. It is the reverse of `euler_stress`.
///
/// The slenderness `lambda = pi sqrt(E / sigma)` at which the Euler stress equals `stress`.
///
/// # Usage
///
/// Use to find the dimensionless slenderness at a target Euler stress; use
/// [`euler_stress`] to compute stress from slenderness instead.
/// `e` is the elastic modulus and `stress` the target stress; both must be finite
/// and positive, in the same stress units. Zero target stress is excluded.
/// Do not mix stress units, such as Pa and `MPa`.
/// Prefer `f64` if `f32` cannot represent the result; overflow gives `NotFinite`.
///
/// # Errors
///
/// `InvalidInput` `"e"` or `"stress"` when the value is not finite and > 0; `NotFinite` when
/// the result overflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_stability::{euler_slenderness, euler_stress};
/// let lambda = euler_slenderness(200_000.0_f64, 250.0).unwrap();
/// let back = euler_stress(200_000.0_f64, lambda).unwrap();
/// assert!((back - 250.0).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// This is the reverse of [`euler_stress`]. [`crate::johnson_transition`] gives the slenderness where the Johnson parabola meets the Euler curve. Method: the [slenderness ratio](https://en.wikipedia.org/wiki/Slenderness_ratio) at which the Euler stress equals a given stress.
///
/// # See also
///
/// - [`euler_stress`]: forward relation.
/// - [`crate::johnson_transition`]: Johnson-to-Euler transition slenderness.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/euler.md#euler_slenderness`.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: see-also; locator missing; not read.
/// - Status: complete.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::euler_slenderness;
/// assert!(euler_slenderness(200e9_f32, 100e6).is_ok());
/// ```
pub fn euler_slenderness<T: Float>(e: T, stress: T) -> Result<T, Error> {
    check_positive("e", e)?;
    check_positive("stress", stress)?;
    finite(T::PI * (e.sqrt() / stress.sqrt()))
}

#[rustfmt::skip]
#[path = "generated/euler.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{euler_load, euler_load_foundation, euler_slenderness, euler_stress};
    use crate::error::Error;

    #[test]
    fn inputs_are_checked() {
        assert!(matches!(
            euler_load(0.0_f64, 1.0, 1.0),
            Err(Error::InvalidInput { name: "e", .. })
        ));
        assert!(matches!(
            euler_load(1.0_f64, f64::NAN, 1.0),
            Err(Error::InvalidInput { name: "i", .. })
        ));
        assert!(matches!(
            euler_load(1.0_f32, 1.0, -1.0),
            Err(Error::InvalidInput { name: "l_eff", .. })
        ));
        assert!(matches!(
            euler_stress(1.0_f64, f64::INFINITY),
            Err(Error::InvalidInput {
                name: "slenderness",
                ..
            })
        ));
        assert!(matches!(
            euler_slenderness(1.0_f64, 0.0),
            Err(Error::InvalidInput { name: "stress", .. })
        ));
        assert_eq!(euler_load(1e30_f32, 1e30, 1.0), Err(Error::NotFinite));
    }

    #[test]
    fn load_is_stress_times_area() {
        // A = 4, I = 1 (r = 0.5), L = 10: P = sigma A.
        let p = euler_load(3.0_f64, 1.0, 10.0).unwrap();
        let s = euler_stress(3.0_f64, 20.0).unwrap();
        assert!((p - 4.0 * s).abs() < 1e-15);
    }

    #[test]
    fn foundation_checks_and_zero_case() {
        assert_eq!(
            euler_load_foundation(3.0_f64, 1.0, 10.0, 0.0),
            Ok([euler_load(3.0_f64, 1.0, 10.0).unwrap(), 1.0])
        );
        assert!(matches!(
            euler_load_foundation(1.0_f64, 1.0, 1.0, -1.0),
            Err(Error::InvalidInput { name: "k_f", .. })
        ));
        assert_eq!(
            euler_load_foundation(1e30_f32, 1e30, 1.0, 0.0),
            Err(Error::NotFinite)
        );
    }
}

use crate::uncertain::{
    Covariance, Measured, Propagated, Uncertain, UncertainError, positive_warning,
};

/// First-order uncertainty for [`euler_load`].
///
/// # Usage
/// Inputs follow the plain argument order and use the same units and nominal domain.
/// A two-standard-deviation interval reaching zero warns with the input name.
/// # Errors
/// Plain input errors, invalid standard deviations/correlations, or a nonfinite derivative.
/// # Arithmetic
/// Nominal caller-type arithmetic preserves the plain bits; derivatives and covariance
/// use f64 evaluation and return the final rounded result in `T`.
/// # Example in `f32`
/// ```
/// use ricemath_stability::{euler::euler_load_u, uncertain::Measured};
/// assert!(euler_load_u(Measured::exact(200.0_f32), Measured::exact(3.0_f32), Measured::exact(2.0_f32)).is_ok());
/// ```
pub fn euler_load_u<T: Float>(
    e: Measured<T>,
    i: Measured<T>,
    l_eff: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    euler_load_uncertainty(
        [e.value(), i.value(), l_eff.value()],
        [e.std_dev(), i.std_dev(), l_eff.std_dev()],
        None,
        false,
    )
    .map(|p| p.output)
}

/// First-order uncertainty for [`euler_load`] with the full gradient.
///
/// # Usage
/// Inputs follow the plain argument order and use the same units and nominal domain.
/// A two-standard-deviation interval reaching zero warns with the input name.
/// # Errors
/// Plain input errors, invalid standard deviations/correlations, or a nonfinite derivative.
/// # Arithmetic
/// Nominal caller-type arithmetic preserves the plain bits; derivatives and covariance
/// use f64 evaluation and return the final rounded result in `T`.
/// # Example in `f32`
/// ```
/// use ricemath_stability::{euler::euler_load_propagate, uncertain::Measured};
/// assert!(euler_load_propagate([200.0_f32, 3.0_f32, 2.0_f32], [0.0_f32; 3], None).is_ok());
/// ```
pub fn euler_load_propagate<T: Float>(
    values: [T; 3],
    deviations: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    euler_load_uncertainty(values, deviations, correlation, true)
}

fn euler_load_uncertainty<T: Float>(
    values: [T; 3],
    deviations: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
    full_gradient: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let names = ["e", "i", "l_eff"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [e, i, l_eff] = values;
    let value = euler_load(e, i, l_eff)?;
    let [e, i, l_eff] = values.map(Float::to_f64);
    let y = euler_load(e, i, l_eff)?;
    let gradient = [y / e, y / i, -2.0 * y / l_eff];
    covariance.finish(
        value,
        gradient,
        positive_warning(values, deviations, names),
        full_gradient,
    )
}

/// First-order uncertainty for [`euler_stress`].
///
/// # Usage
/// Inputs follow the plain argument order and use the same units and nominal domain.
/// A two-standard-deviation interval reaching zero warns with the input name.
/// # Errors
/// Plain input errors, invalid standard deviations/correlations, or a nonfinite derivative.
/// # Arithmetic
/// Nominal caller-type arithmetic preserves the plain bits; derivatives and covariance
/// use f64 evaluation and return the final rounded result in `T`.
/// # Example in `f32`
/// ```
/// use ricemath_stability::{euler::euler_stress_u, uncertain::Measured};
/// assert!(euler_stress_u(Measured::exact(200.0_f32), Measured::exact(100.0_f32)).is_ok());
/// ```
pub fn euler_stress_u<T: Float>(
    e: Measured<T>,
    slenderness: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    euler_stress_uncertainty(
        [e.value(), slenderness.value()],
        [e.std_dev(), slenderness.std_dev()],
        None,
        false,
    )
    .map(|p| p.output)
}

/// First-order uncertainty for [`euler_stress`] with the full gradient.
///
/// # Usage
/// Inputs follow the plain argument order and use the same units and nominal domain.
/// A two-standard-deviation interval reaching zero warns with the input name.
/// # Errors
/// Plain input errors, invalid standard deviations/correlations, or a nonfinite derivative.
/// # Arithmetic
/// Nominal caller-type arithmetic preserves the plain bits; derivatives and covariance
/// use f64 evaluation and return the final rounded result in `T`.
/// # Example in `f32`
/// ```
/// use ricemath_stability::{euler::euler_stress_propagate, uncertain::Measured};
/// assert!(euler_stress_propagate([200.0_f32, 100.0_f32], [0.0_f32; 2], None).is_ok());
/// ```
pub fn euler_stress_propagate<T: Float>(
    values: [T; 2],
    deviations: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    euler_stress_uncertainty(values, deviations, correlation, true)
}

fn euler_stress_uncertainty<T: Float>(
    values: [T; 2],
    deviations: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
    full_gradient: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let names = ["e", "slenderness"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [e, slenderness] = values;
    let value = euler_stress(e, slenderness)?;
    let [e, slenderness] = values.map(Float::to_f64);
    let y = euler_stress(e, slenderness)?;
    let gradient = [y / e, -2.0 * y / slenderness];
    covariance.finish(
        value,
        gradient,
        positive_warning(values, deviations, names),
        full_gradient,
    )
}

/// First-order uncertainty for [`euler_slenderness`].
///
/// # Usage
/// Inputs follow the plain argument order and use the same units and nominal domain.
/// A two-standard-deviation interval reaching zero warns with the input name.
/// # Errors
/// Plain input errors, invalid standard deviations/correlations, or a nonfinite derivative.
/// # Arithmetic
/// Nominal caller-type arithmetic preserves the plain bits; derivatives and covariance
/// use f64 evaluation and return the final rounded result in `T`.
/// # Example in `f32`
/// ```
/// use ricemath_stability::{euler::euler_slenderness_u, uncertain::Measured};
/// assert!(euler_slenderness_u(Measured::exact(200.0_f32), Measured::exact(100.0_f32)).is_ok());
/// ```
pub fn euler_slenderness_u<T: Float>(
    e: Measured<T>,
    stress: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    euler_slenderness_uncertainty(
        [e.value(), stress.value()],
        [e.std_dev(), stress.std_dev()],
        None,
        false,
    )
    .map(|p| p.output)
}

/// First-order uncertainty for [`euler_slenderness`] with the full gradient.
///
/// # Usage
/// Inputs follow the plain argument order and use the same units and nominal domain.
/// A two-standard-deviation interval reaching zero warns with the input name.
/// # Errors
/// Plain input errors, invalid standard deviations/correlations, or a nonfinite derivative.
/// # Arithmetic
/// Nominal caller-type arithmetic preserves the plain bits; derivatives and covariance
/// use f64 evaluation and return the final rounded result in `T`.
/// # Example in `f32`
/// ```
/// use ricemath_stability::{euler::euler_slenderness_propagate, uncertain::Measured};
/// assert!(euler_slenderness_propagate([200.0_f32, 100.0_f32], [0.0_f32; 2], None).is_ok());
/// ```
pub fn euler_slenderness_propagate<T: Float>(
    values: [T; 2],
    deviations: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    euler_slenderness_uncertainty(values, deviations, correlation, true)
}

fn euler_slenderness_uncertainty<T: Float>(
    values: [T; 2],
    deviations: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
    full_gradient: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let names = ["e", "stress"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [e, stress] = values;
    let value = euler_slenderness(e, stress)?;
    let [e, stress] = values.map(Float::to_f64);
    let y = euler_slenderness(e, stress)?;
    let gradient = [y / (2.0 * e), -y / (2.0 * stress)];
    covariance.finish(
        value,
        gradient,
        positive_warning(values, deviations, names),
        full_gradient,
    )
}

/// First-order uncertainty for [`stepped_column_factor`].
///
/// # Usage
/// Inputs follow the plain argument order and use the same units and nominal domain.
/// A two-standard-deviation interval reaching zero warns with the input name.
/// # Errors
/// Plain input errors, invalid standard deviations/correlations, or a nonfinite derivative.
/// # Arithmetic
/// Nominal caller-type arithmetic preserves the plain bits; derivatives and covariance
/// use f64 evaluation and return the final rounded result in `T`.
/// # Example in `f32`
/// ```
/// use ricemath_stability::{euler::stepped_column_factor_u, uncertain::Measured};
/// assert!(stepped_column_factor_u(Measured::exact(200.0_f32), Measured::exact(3.0_f32), Measured::exact(1.0_f32), Measured::exact(1.0_f32), Measured::exact(3.0_f32), Measured::exact(2.0_f32), Measured::exact(1.0_f32)).is_ok());
/// ```
pub fn stepped_column_factor_u<T: Float>(
    e: Measured<T>,
    i1: Measured<T>,
    l1: Measured<T>,
    n1: Measured<T>,
    i2: Measured<T>,
    l2: Measured<T>,
    n2: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    stepped_column_factor_uncertainty(
        [
            e.value(),
            i1.value(),
            l1.value(),
            n1.value(),
            i2.value(),
            l2.value(),
            n2.value(),
        ],
        [
            e.std_dev(),
            i1.std_dev(),
            l1.std_dev(),
            n1.std_dev(),
            i2.std_dev(),
            l2.std_dev(),
            n2.std_dev(),
        ],
        None,
        false,
    )
    .map(|p| p.output)
}

/// First-order uncertainty for [`stepped_column_factor`] with the full gradient.
///
/// # Usage
/// Inputs follow the plain argument order and use the same units and nominal domain.
/// A two-standard-deviation interval reaching zero warns with the input name.
/// # Errors
/// Plain input errors, invalid standard deviations/correlations, or a nonfinite derivative.
/// # Arithmetic
/// Nominal caller-type arithmetic preserves the plain bits; derivatives and covariance
/// use f64 evaluation and return the final rounded result in `T`.
/// # Example in `f32`
/// ```
/// use ricemath_stability::{euler::stepped_column_factor_propagate, uncertain::Measured};
/// assert!(stepped_column_factor_propagate([200.0_f32, 3.0_f32, 1.0_f32, 1.0_f32, 3.0_f32, 2.0_f32, 1.0_f32], [0.0_f32; 7], None).is_ok());
/// ```
pub fn stepped_column_factor_propagate<T: Float>(
    values: [T; 7],
    deviations: [T; 7],
    correlation: Option<[[T; 7]; 7]>,
) -> Result<Propagated<T, 7>, UncertainError> {
    stepped_column_factor_uncertainty(values, deviations, correlation, true)
}

fn stepped_column_factor_uncertainty<T: Float>(
    values: [T; 7],
    deviations: [T; 7],
    correlation: Option<[[T; 7]; 7]>,
    full_gradient: bool,
) -> Result<Propagated<T, 7>, UncertainError> {
    let names = ["e", "i1", "l1", "n1", "i2", "l2", "n2"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [e, i1, l1, n1, i2, l2, n2] = values;
    let value = stepped_column_factor(e, i1, l1, n1, i2, l2, n2)?;
    let [e, i1, l1, n1, i2, l2, n2] = values.map(Float::to_f64);
    let y = stepped_column_factor(e, i1, l1, n1, i2, l2, n2)?;
    let a = libm::sqrt(y * n1 / (e * i1)) * l1;
    let b = libm::sqrt(y * n2 / (e * i2)) * l2;
    let wa = a / (libm::sin(a) * libm::cos(a));
    let wb = b / (libm::sin(b) * libm::cos(b));
    // Implicit derivative of log(n2*r*tan(a)*tan(b)/n1) = 0.
    let scale = -y / (wa + wb);
    let gradient = [
        scale * -(wa + wb) / e,
        scale * -(wa + 1.0) / i1,
        scale * 2.0 * wa / l1,
        scale * (wa - 1.0) / n1,
        scale * (1.0 - wb) / i2,
        scale * 2.0 * wb / l2,
        scale * (wb + 1.0) / n2,
    ];
    covariance.finish(
        value,
        gradient,
        positive_warning(values, deviations, names),
        full_gradient,
    )
}

/// Independently available foundation load and half-wave number.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FoundationUncertain<T> {
    /// Critical load; a continuous corner can give a near-limit warning.
    pub load: crate::uncertain::Field<T>,
    /// Half-wave number; unavailable near a mode crossing.
    pub mode: crate::uncertain::Field<T>,
}
/// Foundation outputs together with their full input gradients.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FoundationPropagated<T> {
    /// Critical load and gradient in `[e, i, l, k_f]` order.
    pub load: Result<Propagated<T, 4>, crate::uncertain::Unavailable>,
    /// Half-wave number and gradient, or its jump reason.
    pub mode: Result<Propagated<T, 4>, crate::uncertain::Unavailable>,
}

/// Uncertain critical load and mode of [`euler_load_foundation`].
///
/// # Usage
/// Inputs have the plain units and domains. Each output is available separately.
/// Near a mode crossing, the load uses the largest full-side uncertainty and warns;
/// the integer mode is unavailable. Input intervals reaching zero warn by input name.
/// # Errors
/// Plain input errors, bad standard deviations, or no available output.
/// # Arithmetic
/// Nominal caller-type arithmetic preserves plain bits; `f64` derivative and covariance
/// evaluation returns the final rounded result in `T`.
/// # Example in `f32`
/// ```
/// use ricemath_stability::{euler::euler_load_foundation_u, uncertain::Measured};
/// let result = euler_load_foundation_u(Measured::exact(200.0_f32),
///     Measured::exact(3.0), Measured::exact(2.0), Measured::exact(0.0)).unwrap();
/// assert_eq!(result.mode.unwrap().value, 1.0);
/// ```
pub fn euler_load_foundation_u<T: Float>(
    e: Measured<T>,
    i: Measured<T>,
    l: Measured<T>,
    k_f: Measured<T>,
) -> Result<FoundationUncertain<T>, UncertainError> {
    let values = [e.value(), i.value(), l.value(), k_f.value()];
    let deviations = [e.std_dev(), i.std_dev(), l.std_dev(), k_f.std_dev()];
    if deviations.iter().all(|u| *u == T::ZERO) {
        let [load, mode] = euler_load_foundation(e.value(), i.value(), l.value(), k_f.value())?;
        let exact = |value| {
            Ok(Uncertain {
                value,
                std_dev: T::ZERO,
                warning: None,
            })
        };
        return Ok(FoundationUncertain {
            load: exact(load),
            mode: exact(mode),
        });
    }
    let result = euler_load_foundation_propagate(values, deviations, None)?;
    Ok(FoundationUncertain {
        load: result.load.map(|p| p.output),
        mode: result.mode.map(|p| p.output),
    })
}

/// Full-gradient uncertainty for [`euler_load_foundation`].
///
/// # Usage
/// Arrays follow `[e, i, l, k_f]`; correlations are optional. Load and mode
/// remain independent fields. An exact point on a mode crossing has no unique gradient.
/// # Errors
/// Plain input errors, invalid deviations/correlations, or no available output.
/// # Arithmetic
/// Nominal caller-type arithmetic preserves plain bits; `f64` derivative and covariance
/// evaluation returns the final rounded result in `T`.
/// # Example in `f32`
/// ```
/// use ricemath_stability::euler::euler_load_foundation_propagate;
/// assert!(euler_load_foundation_propagate([200.0_f32, 3.0, 2.0, 0.0], [0.0; 4], None).is_ok());
/// ```
pub fn euler_load_foundation_propagate<T: Float>(
    values: [T; 4],
    deviations: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<FoundationPropagated<T>, UncertainError> {
    use crate::uncertain::{Unavailable, warning};
    let names = ["e", "i", "l", "k_f"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [et, it, lt, kt] = values;
    let [load, mode] = euler_load_foundation(et, it, lt, kt)?;
    let [e, i, l, k_f] = values.map(Float::to_f64);
    let pi2 = core::f64::consts::PI * core::f64::consts::PI;
    let scale = (l * l / pi2) * (l * l / pi2) / (e * i);
    let z = k_f * scale;
    let dz = [-z / e, -z / i, 4.0 * z / l, scale];
    let uz = covariance.deviation(dz);
    let boundary_index = |z: f64| (libm::sqrt(1.0 + 4.0 * libm::sqrt(z.max(0.0))) - 1.0) * 0.5;
    let radius = 2.0 * uz + 16.0 * f64::EPSILON * z;
    let lower = boundary_index(z - radius);
    let upper = boundary_index(z + radius);
    let low_mode = if lower <= libm::floor(lower) {
        lower.max(1.0)
    } else {
        libm::floor(lower) + 1.0
    };
    let high_mode = (libm::floor(upper) + 1.0).max(1.0);
    let gradient_at = |m: f64| {
        let q2 = pi2 * m * m / (l * l);
        let base = q2 * e * i;
        let support = k_f / q2;
        [q2 * i, q2 * e, 2.0 * (support - base) / l, 1.0 / q2]
    };
    let mut gradient = gradient_at(mode.to_f64());
    let mut notice = positive_warning(values, deviations, names);
    let crossing = low_mode < high_mode;
    let unavailable = Unavailable {
        reason: "k_f mode crossing has a discontinuous half-wave number",
    };
    if crossing {
        if deviations.iter().all(|u| *u == T::ZERO) {
            return Err(UncertainError::Unavailable(Unavailable {
                reason: "k_f mode crossing has no unique load gradient",
            }));
        }
        // For t=m², ||a*t+b/t||² is convex. Thus the largest covariance
        // norm over every intervening side occurs at one of the two extreme modes.
        let left = gradient_at(low_mode);
        let right = gradient_at(high_mode);
        gradient = if covariance.deviation(left) >= covariance.deviation(right) {
            left
        } else {
            right
        };
        notice = Some(warning("k_f mode crossing"));
    }
    let result = covariance.finish(load, gradient, notice, true)?;
    let mode = if crossing {
        Err(unavailable)
    } else {
        Ok(covariance.finish(mode, [0.0; 4], notice, true)?)
    };
    Ok(FoundationPropagated {
        load: Ok(result),
        mode,
    })
}
