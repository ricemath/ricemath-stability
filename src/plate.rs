//! Elastic buckling of flat rectangular plates: simply supported coefficients under
//! uniaxial and biaxial compression, the critical stress, and the exact uniaxial
//! coefficient with simply supported loaded edges and clamped unloaded edges.
//!
//! The plate has the length `a` (in the direction of the stress `sigma_x`), the width `b`
//! and the thickness `t`; `alpha = a / b`. The critical stress is
//! `sigma_x = k pi^2 E / (12 (1 - nu^2)) (t / b)^2`. With `m` half waves along `a` and one
//! across `b`: `k = (m / alpha + alpha / m)^2` (one direction) and, for `sigma_y = phi sigma_x`,
//! `k = (mu + 1)^2 / (mu + phi)`, `mu = (m / alpha)^2`, where `mu + phi > 0`. For `phi <= 2`
//! one half wave across `b` gives the smallest value. Both functions give
//! `[k, m]` (`m` as a float). Method (this order; the fixtures were measured with it):
//!
//! ```text
//! plate_k_compression: m0 = max(1, floor(alpha)); m1 = m0 + 1
//!     kk(m) = (m / alpha + alpha / m) * (m / alpha + alpha / m)
//!     kk(m1) < kk(m0): [kk(m1), m1]  else [kk(m0), m0]
//! plate_k_biaxial: x = alpha * sqrt(max(0, 1 - 2 * phi)); m0 = max(1, floor(x)); m1 = m0 + 1
//!     kk(m): mu = (m / alpha) * (m / alpha); den = mu + phi; den <= 0: +infinity
//!            else (mu + 1) * (mu + 1) / den
//!     kk(m1) < kk(m0): [kk(m1), m1]  else [kk(m0), m0]
//! plate_critical_stress: r = t / b;  k * (pi * pi) * e / (12 * ((1 - nu) * (1 + nu))) * r * r
//! ```
//!
//! Inputs, in this order: `alpha` finite and > 0 (`InvalidInput` `"alpha"`); `phi` finite
//! and <= 2 (`"phi"`); `k`, `e` finite and > 0; `nu` finite, > -1 and <= 0.5 (`"nu"`); `t`,
//! `b` finite and > 0. A result that is not finite gives `NotFinite`.
//!
//! Fixture rows: `args` in the order of the signature; `index` 0 (k) and 1 (m) for the two
//! coefficient functions, 0 for the stress.

use crate::error::{Error, check_finite, check_positive, finite, invalid};
use crate::float::Float;

/// Tells you the buckling coefficient of a flat rectangular plate that is pushed along its length. Use it before `plate_critical_stress`.
///
/// The buckling coefficient of a simply supported plate compressed along its length, and the
/// half-wave number that gives it.
///
/// The plate has length `a`, width `b` and `alpha = a / b`. With `m` half waves along `a`
/// and one across `b`,
///
/// ```text
/// k = (m / alpha + alpha / m)^2
/// ```
///
/// The result is `[k, m]` (`m` as a float): the smaller of `m0 = max(1, floor(alpha))` and
/// `m0 + 1`. On a tie the smaller `m` is kept. `k` is 4 when `alpha` is a whole number, and
/// it is at least 4. `alpha` must be finite and greater than 0.
///
/// # Usage
///
/// Use for a rectangular plate with all edges simply supported, compressed along
/// its length. Use [`plate_k_biaxial`] if stress also acts across the width.
/// `alpha = a / b` is dimensionless, finite and positive; 0.1 to `1e6` is tested.
/// Returns dimensionless `[k, m]`, with the half-wave count `m` stored as a float.
/// Use `k` in [`plate_critical_stress`]. Do not invert the aspect ratio or treat `m` as stress.
///
/// # Errors
///
/// `InvalidInput` `"alpha"` when `alpha` is not finite and greater than 0; `NotFinite` when
/// `k` overflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_stability::plate_k_compression;
/// // A square plate buckles in one half wave with k = 4.
/// let [k, m] = plate_k_compression(1.0_f64).unwrap();
/// assert!((k - 4.0).abs() < 1e-12);
/// assert!((m - 1.0).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// Pass `k` to [`plate_critical_stress`]. When a stress also acts across the width, use [`plate_k_biaxial`]. Method: [plate buckling](https://en.wikipedia.org/wiki/Buckling) with simply supported edges.
///
/// # See also
///
/// - [`plate_k_biaxial`]: additional transverse stress.
/// - [`plate_critical_stress`]: stress from the coefficient.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::plate_k_compression;
/// assert!(plate_k_compression(1.0_f32).is_ok());
/// ```
pub fn plate_k_compression<T: Float>(alpha: T) -> Result<[T; 2], Error> {
    check_positive("alpha", alpha)?;
    let m0 = alpha.floor().max(T::ONE);
    let m1 = m0 + T::ONE;
    smaller(compression_k(m0, alpha), m0, compression_k(m1, alpha), m1)
}

/// Tells you the buckling coefficient of a flat plate that is pushed along its length and also pushed or pulled across its width.
///
/// The buckling coefficient of a simply supported plate under `sigma_y = phi * sigma_x`, and
/// the half-wave number along the length.
///
/// With one half wave across the width and `mu = (m / alpha)^2`,
///
/// ```text
/// k = (mu + 1)^2 / (mu + phi)    (mu + phi > 0)
/// ```
///
/// The result is `[k, m]` (`m` as a float) for the smaller of the two whole values of `m`
/// next to `alpha * sqrt(max(0, 1 - 2 phi))`. On a tie the smaller `m` is kept. For
/// `phi <= 2` one half wave across the width is the minimum. `phi = 0` is compression in
/// one direction. `alpha` must be finite and greater than 0; `phi` must be finite and at
/// most 2.
///
/// # Usage
///
/// Use for a rectangular plate with all edges simply supported under stresses
/// `sigma_y = phi * sigma_x`; use [`plate_k_compression`] for uniaxial compression.
/// `alpha = a / b` is finite and positive (0.1 to `1e6` tested); `phi` is finite and
/// at most 2. Both are dimensionless; negative `phi` represents transverse tension.
/// Returns dimensionless `[k, m]`, with the half-wave count `m` stored as a float.
/// Do not discard the sign of `phi` or use this one-half-wave model for `phi > 2`.
///
/// # Errors
///
/// `InvalidInput` `"alpha"` when `alpha` is not finite and greater than 0; `"phi"` when
/// `phi` is not finite or is greater than 2; `NotFinite` when `k` overflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_stability::{plate_k_biaxial, plate_k_compression};
/// // No stress across the width: the same coefficient as compression in one direction.
/// let [k, m] = plate_k_biaxial(1.0_f64, 0.0).unwrap();
/// let [kc, mc] = plate_k_compression(1.0_f64).unwrap();
/// assert!((k - kc).abs() < 1e-12 && (m - mc).abs() < 1e-12);
/// assert!((k - 4.0).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// Pass `k` to [`plate_critical_stress`]. With `phi = 0`, use [`plate_k_compression`]. Method: [plate buckling](https://en.wikipedia.org/wiki/Buckling) with simply supported edges and a cross stress.
///
/// # See also
///
/// - [`plate_k_compression`]: uniaxial coefficient.
/// - [`plate_critical_stress`]: stress from the coefficient.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::plate_k_biaxial;
/// assert!(plate_k_biaxial(1.0_f32, 0.5).is_ok());
/// ```
pub fn plate_k_biaxial<T: Float>(alpha: T, phi: T) -> Result<[T; 2], Error> {
    check_positive("alpha", alpha)?;
    check_phi(phi)?;
    let x = alpha * (T::ONE - T::TWO * phi).max(T::ZERO).sqrt();
    let m0 = x.floor().max(T::ONE);
    let m1 = m0 + T::ONE;
    smaller(biaxial_k(m0, alpha, phi), m0, biaxial_k(m1, alpha, phi), m1)
}

/// Tells you the stress at which a flat plate starts to buckle, when you know its coefficient, material, thickness and width.
///
/// The critical longitudinal stress of a simply supported rectangular plate.
///
/// ```text
/// sigma_x = k * pi^2 * E / (12 * (1 - nu^2)) * (t / b)^2
/// ```
///
/// `k` is a buckling coefficient, `e` the modulus of elasticity, `nu` Poisson's ratio, `t`
/// the thickness and `b` the width. The value is unit-neutral. `k` and `e` must be finite
/// and greater than 0. `nu` must be finite, greater than -1 and at most 1/2. `t` and `b`
/// must be finite and greater than 0.
///
/// # Usage
///
/// Use to turn a simply supported plate coefficient from [`plate_k_compression`]
/// or [`plate_k_biaxial`] into critical longitudinal stress.
/// `k` is dimensionless; `e` is the elastic modulus in stress units; `t` is thickness
/// and `b` width in the same length units. All must be finite and positive.
/// `nu` is dimensionless Poisson's ratio, finite in `(-1, 0.5]`.
/// The result has the units of `e`. Do not mix thickness and width units or use `nu = -1`.
///
/// # Errors
///
/// `InvalidInput` `"k"`, `"e"`, `"t"` or `"b"` when the value is not finite and greater
/// than 0; `"nu"` when `nu` is not finite or lies outside `(-1, 1/2]`; `NotFinite` when
/// the stress overflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_stability::plate_critical_stress;
/// // Modulus in MPa; thickness and width in mm. The result is in MPa.
/// let s = plate_critical_stress(4.0_f64, 200_000.0, 0.3, 2.0, 200.0).unwrap();
/// assert!(s > 0.0 && s < 200_000.0);
/// ```
///
/// # How it fits
///
/// Get `k` from [`plate_k_compression`] or [`plate_k_biaxial`] first. The formula uses [Poisson's ratio](https://en.wikipedia.org/wiki/Poisson%27s_ratio) `nu`. Method: the classic plate buckling formula.
///
/// # See also
///
/// - [`plate_k_compression`]: uniaxial coefficient and half-wave count.
/// - [`plate_k_biaxial`]: biaxial coefficient and half-wave count.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::plate_critical_stress;
/// assert!(plate_critical_stress(4.0_f32, 200e9, 0.3, 0.01, 0.5).is_ok());
/// ```
pub fn plate_critical_stress<T: Float>(k: T, e: T, nu: T, t: T, b: T) -> Result<T, Error> {
    check_positive("k", k)?;
    check_positive("e", e)?;
    check_nu(nu)?;
    check_positive("t", t)?;
    check_positive("b", b)?;
    let r = t / b;
    finite(k * (T::PI * T::PI) * e / (T::from_u32(12) * ((T::ONE - nu) * (T::ONE + nu))) * r * r)
}

/// `phi` finite and at most 2.
fn check_phi<T: Float>(phi: T) -> Result<(), Error> {
    check_finite("phi", phi)?;
    if phi > T::TWO {
        Err(invalid("phi", "must be finite and at most 2"))
    } else {
        Ok(())
    }
}

/// `nu` finite, greater than -1 and at most 1/2.
fn check_nu<T: Float>(nu: T) -> Result<(), Error> {
    check_finite("nu", nu)?;
    if nu <= -T::ONE || nu > T::HALF {
        Err(invalid(
            "nu",
            "must be finite, greater than -1 and at most 1/2",
        ))
    } else {
        Ok(())
    }
}

/// `(m / alpha + alpha / m)^2`, in that multiplication order.
fn compression_k<T: Float>(m: T, alpha: T) -> T {
    let v = m / alpha + alpha / m;
    v * v
}

/// `(mu + 1)^2 / (mu + phi)` with `mu = (m / alpha)^2`, or `+infinity` when the denominator
/// is not positive.
fn biaxial_k<T: Float>(m: T, alpha: T, phi: T) -> T {
    let mu = (m / alpha) * (m / alpha);
    let den = mu + phi;
    if den <= T::ZERO {
        T::INFINITY
    } else {
        let sum = mu + T::ONE;
        (sum * sum) / den
    }
}

/// Keeps the smaller coefficient. Equal coefficients keep `m0`, the smaller half-wave number.
fn smaller<T: Float>(k0: T, m0: T, k1: T, m1: T) -> Result<[T; 2], Error> {
    let (k, m) = if k1 < k0 { (k1, m1) } else { (k0, m0) };
    Ok([finite(k)?, finite(m)?])
}

/// The coefficient `[k, m]` for simply supported loaded edges and clamped unloaded edges.
/// With `alpha = a/b` and `w = Y(y) sin(m pi x/a)`, `sigma_cr = k pi^2 D/(b^2 t)`.
/// For `Q = m pi/(2 alpha)`, `R = sqrt(z^2+2 Q^2)`, the symmetric mode solves
/// `z tan(z)+R tanh(R)=0` on `(pi/2, pi)`, using pole-free bisection of
/// `-(z sin(z)/R+tanh(R) cos(z))`; then `k_m = (2 (z^2+Q^2)/(pi Q))^2`.
/// Candidate modes bracket the single minimum near `alpha/m=0.66`; ties keep smaller `m`.
/// libm evaluates tanh in double precision, rounded to `T`.
///
/// # Usage
///
/// Call it for a plate with simply supported loaded edges and clamped unloaded edges. Use `k` in
/// [`plate_critical_stress`].
///
/// # Errors
///
/// `InvalidInput` for nonfinite or nonpositive `alpha`; `NotFinite` on overflow;
/// `NotConverged` for unrepresentable consecutive modes or a root search failure.
///
/// # Examples
///
/// ```
/// use ricemath_stability::plate::plate_k_compression_clamped;
/// let [k, m] = plate_k_compression_clamped(1.0_f64).unwrap();
/// assert!(k > 6.97 && m >= 1.0);
/// ```
///
/// # See also
///
/// - [`plate_k_compression`]: simply supported unloaded edges.
/// - [`plate_critical_stress`]: the stress from `k`.
///
/// # Arithmetic
/// Mixed evaluation: ordinary operations are evaluated in `T`; the hyperbolic tangent uses f64 evaluation through `libm` and is converted to `T`, so the returned value is the last rounded result in `T`.
/// # Example in `f32`
/// ```
/// use ricemath_stability::plate::plate_k_compression_clamped;
/// assert!(plate_k_compression_clamped(1.0_f32).is_ok());
/// ```
pub fn plate_k_compression_clamped<T: Float>(alpha: T) -> Result<[T; 2], Error> {
    check_positive("alpha", alpha)?;
    let mut lo = (alpha / T::from_f64(0.7)).floor().max(T::ONE);
    let mut hi = finite((alpha / T::from_f64(0.6)).floor() + T::ONE)?;
    if hi >= T::TWO / T::EPSILON {
        return Err(Error::NotConverged { steps: 0 });
    }
    while hi - lo > T::from_f64(256.0) {
        let mid = lo + ((hi - lo) * T::HALF).floor();
        if clamped_k(alpha, mid)? <= clamped_k(alpha, mid + T::ONE)? {
            hi = mid;
        } else {
            lo = mid + T::ONE;
        }
    }
    let mut best = [clamped_k(alpha, lo)?, lo];
    let mut m = lo + T::ONE;
    while m <= hi {
        let [k, n] = best;
        best = smaller(k, n, clamped_k(alpha, m)?, m)?;
        m = m + T::ONE;
    }
    Ok(best)
}
fn clamped_k<T: Float>(alpha: T, m: T) -> Result<T, Error> {
    let q = finite(T::FRAC_PI_2 / (alpha / m))?;
    let factor = T::TWO / T::PI;
    let leading = factor * q;
    finite(leading * leading)?;
    let z = crate::solve::bisect(
        |z: T| {
            let r = z.hypot(T::TWO.sqrt() * q);
            let hyperbolic = T::from_f64(libm::tanh(r.to_f64()));
            -(z / r * z.sin() + hyperbolic * z.cos())
        },
        T::FRAC_PI_2,
        T::PI,
    )?;
    let v = factor * (z * (z / q) + q);
    finite(v * v)
}

/// The coefficient `k` for simply supported loaded edges, one unloaded edge simply supported
/// and the other free. With `alpha = a/b` and `sigma_cr = k pi^2 D/(b^2 t)`.
/// With `b = 1`, `w = Y(y) sin(m pi x/a)`, `q = m pi/alpha`, `s = pi sqrt(k)`,
/// `A = sqrt(s q + q^2)` and `B = sqrt(s q - q^2)` the eigen-equation is
/// `B (A^2 - nu q^2)^2 tanh(A) = A (B^2 + nu q^2)^2 tan(B)`. The code solves its pole-free form
/// (both sides multiplied by `cos B`) with `m = 1`, which governs because `k_m(alpha) = k_1(alpha/m)`
/// and `k_1` falls with `alpha`. The search runs in `k` over `(1/alpha^2, (alpha + 1/alpha)^2]`
/// on 64 steps spaced by a constant ratio. The first sign change brackets the lowest root, which
/// bisection refines. libm evaluates the residual in double precision, rounded to `T`,
/// to preserve its sign for long plates with `f32` inputs.
///
/// # Usage
///
/// Call it for an outstand plate: loaded edges and the edge `y = 0` simply supported, the edge
/// `y = b` free. `alpha = a/b` is finite and positive; `nu` is Poisson's ratio in `[0, 1/2]`.
/// The result is the dimensionless `k`; use it in [`plate_critical_stress`] with `b` the width of
/// the outstand. Do not use it for other edge conditions.
///
/// # Errors
///
/// `InvalidInput` `"alpha"` when `alpha` is not finite and greater than 0, or when the lowest
/// root is not inside the search interval (the root is then not supported for this `alpha` and
/// `nu`); `"nu"` when `nu` is not finite or lies outside `[0, 1/2]`; `NotFinite` when an
/// intermediate value overflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_stability::plate::plate_k_compression_free_edge;
/// let k = plate_k_compression_free_edge(20.0_f64, 0.3).unwrap();
/// assert!(k > 0.4 && k < 0.5);
/// ```
///
/// # See also
///
/// - [`plate_k_compression`]: simply supported unloaded edges.
/// - [`plate_k_compression_clamped`]: clamped unloaded edges.
/// - [`plate_critical_stress`]: the stress from `k`.
///
/// # Arithmetic
/// Mixed evaluation: the residual and the root search use f64 evaluation through `libm` (the sign of the residual needs it for long plates), and the root is converted to `T`, so the returned value is the last rounded result in `T`.
/// # Example in `f32`
/// ```
/// use ricemath_stability::plate::plate_k_compression_free_edge;
/// assert!(plate_k_compression_free_edge(1.0_f32, 0.3).is_ok());
/// ```
pub fn plate_k_compression_free_edge<T: Float>(alpha: T, nu: T) -> Result<T, Error> {
    check_positive("alpha", alpha)?;
    check_nu(nu)?;
    if nu < T::ZERO {
        return Err(invalid("nu", "must be nonnegative"));
    }
    let lo = finite(T::ONE / (alpha * alpha))?;
    let hi = finite((alpha + T::ONE / alpha) * (alpha + T::ONE / alpha))?;
    let ratio = T::from_f64(libm::exp(libm::log(hi.to_f64() / lo.to_f64()) / 64.0));
    let mut kp = lo * ratio;
    let mut fp = free_edge_f(alpha, nu, kp)?;
    for step in 2..=64_u32 {
        let k = if step == 64 { hi } else { kp * ratio };
        let f = free_edge_f(alpha, nu, k)?;
        if fp == T::ZERO {
            return Ok(kp);
        }
        if (fp < T::ZERO && f > T::ZERO) || (fp > T::ZERO && f < T::ZERO) {
            let sign = if fp < T::ZERO { T::ONE } else { -T::ONE };
            return crate::solve::bisect(
                |x: T| sign * free_edge_f(alpha, nu, x).unwrap_or(T::NAN),
                kp,
                k,
            );
        }
        kp = k;
        fp = f;
    }
    Err(invalid(
        "alpha",
        "the lowest root is not inside the search interval",
    ))
}

/// Pole-free eigen-function of the free-edge plate at the coefficient `k` (`m = 1`).
fn free_edge_f<T: Float>(alpha: T, nu: T, k: T) -> Result<T, Error> {
    // Double precision preserves the residual sign for long plates with f32 inputs.
    let q = core::f64::consts::PI / alpha.to_f64();
    let s = core::f64::consts::PI * libm::sqrt(k.to_f64());
    let a = libm::sqrt(s * q + q * q);
    let b = libm::sqrt((s * q - q * q).max(0.0));
    let u = a * a - nu.to_f64() * q * q;
    let v = b * b + nu.to_f64() * q * q;
    finite(T::from_f64(
        b * (u * u) * libm::tanh(a) * libm::cos(b) - a * (v * v) * libm::sin(b),
    ))
}

use crate::uncertain::{
    Covariance, Measured, Propagated, Uncertain, UncertainError, positive_warning, range_warning,
};

fn plate_critical_stress_uncertainty<T: Float>(
    values: [T; 5],
    deviations: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
    full_gradient: bool,
) -> Result<Propagated<T, 5>, UncertainError> {
    let names = ["k", "e", "nu", "t", "b"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [k_t, e_t, nu_t, t_t, b_t] = values;
    let value = plate_critical_stress(k_t, e_t, nu_t, t_t, b_t)?;
    let [k, e, nu, t, b] = values.map(Float::to_f64);
    let [u_k, u_e, u_nu, u_t, u_b] = deviations;
    let s = value.to_f64();
    let gradient = [
        s / k,
        s / e,
        s * 2.0 * nu / (1.0 - nu * nu),
        2.0 * s / t,
        -2.0 * s / b,
    ];
    let warning = positive_warning(
        [k_t, e_t, t_t, b_t],
        [u_k, u_e, u_t, u_b],
        ["k", "e", "t", "b"],
    )
    .or_else(|| {
        range_warning(
            [nu_t],
            [u_nu],
            ["nu"],
            [(-0.999_999_999_999_999_9, 0.5, false)],
        )
    });
    covariance.finish(value, gradient, warning, full_gradient)
}

/// First-order uncertainty for [`plate_critical_stress`].
///
/// # Usage
/// `e` and the result are stresses; `t` and `b` are lengths; `k` and `nu` are dimensionless. One `Measured` argument for each real input, in the plain argument order.
/// A two-standard-deviation interval that leaves the input range gives the `near_limit` warning
/// that names the input; the nominal value must lie inside the range, as in the plain call.
/// # Errors
/// Plain input errors, invalid standard deviations, or a nonfinite derivative.
/// # Arithmetic
/// The value has the bits of the plain result; derivatives and covariance use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`plate_critical_stress`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::{plate::plate_critical_stress_u, uncertain::Measured};
/// assert!(plate_critical_stress_u(Measured::exact(4.0_f32), Measured::exact(2e5), Measured::exact(0.3), Measured::exact(10.0), Measured::exact(200.0)).is_ok());
/// ```
pub fn plate_critical_stress_u<T: Float>(
    k: Measured<T>,
    e: Measured<T>,
    nu: Measured<T>,
    t: Measured<T>,
    b: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    plate_critical_stress_uncertainty(
        [k.value(), e.value(), nu.value(), t.value(), b.value()],
        [
            k.std_dev(),
            e.std_dev(),
            nu.std_dev(),
            t.std_dev(),
            b.std_dev(),
        ],
        None,
        false,
    )
    .map(|p| p.output)
}

/// First-order uncertainty and the full gradient for [`plate_critical_stress`].
///
/// # Usage
/// Takes arrays of values and standard deviations in the plain argument order and an optional
/// correlation matrix (symmetric, diagonal 1, positive semidefinite). The gradient holds the
/// partial derivative of every input, also of an exact input.
/// # Errors
/// Plain input errors, invalid standard deviations or correlations, or a nonfinite derivative.
/// # Arithmetic
/// The value has the bits of the plain result; derivatives and covariance use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`plate_critical_stress_u`]: one `Measured` argument for each input.
/// # Examples
/// ```
/// use ricemath_stability::plate::plate_critical_stress_propagate;
/// assert!(plate_critical_stress_propagate([4.0_f32, 2e5, 0.3, 10.0, 200.0], [0.0_f32; 5], None).is_ok());
/// ```
pub fn plate_critical_stress_propagate<T: Float>(
    values: [T; 5],
    deviations: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    plate_critical_stress_uncertainty(values, deviations, correlation, true)
}

#[cfg(test)]
mod tests {
    use super::smaller;

    #[test]
    fn clamped_search_agrees_with_exhaustive_candidate_evaluation() {
        // Given representable modes, when the narrowed search selects a mode,
        // then exhaustive evaluation of the same eigenvalues selects its bits.
        for alpha in [0.2_f64, 1.0, 1000.0, 1075.2, 2000.0] {
            let mut best = [f64::INFINITY, 0.0];
            for mode in 1..=4000_u32 {
                let m = f64::from(mode);
                let k = super::clamped_k(alpha, m).unwrap();
                let [old_k, old_m] = best;
                best = smaller(old_k, old_m, k, m).unwrap();
            }
            let [k, m] = super::plate_k_compression_clamped(alpha).unwrap();
            let [expected_k, expected_m] = best;
            assert_eq!(k.to_bits(), expected_k.to_bits());
            assert_eq!(m.to_bits(), expected_m.to_bits());
        }
    }

    #[test]
    fn clamped_large_modes_keep_the_smallest_computed_coefficient() {
        // Given neighbouring large modes, when selection finishes, then no
        // nearby mode has a smaller coefficient or an earlier equal coefficient.
        for alpha in [1.0e7_f64, 1.0e8, 1.0e9, 1075.2 * 1_048_576.0] {
            let [k, m] = super::plate_k_compression_clamped(alpha).unwrap();
            for offset in -256_i32..=256 {
                let candidate = m + f64::from(offset);
                let other = super::clamped_k(alpha, candidate).unwrap();
                assert!(other >= k, "alpha {alpha}: mode {candidate} beats {m}");
                if other.to_bits() == k.to_bits() {
                    assert!(
                        candidate >= m,
                        "alpha {alpha}: earlier tie {candidate} before {m}"
                    );
                }
            }
        }
    }

    #[test]
    fn smaller_keeps_the_first_pair_on_equal_coefficients() {
        // Equal coefficients keep the smaller half-wave number, the first pair.
        assert_eq!(smaller(2.0_f64, 3.0, 2.0, 4.0), Ok([2.0, 3.0]));
        // A strictly smaller second coefficient wins, and a larger one loses.
        assert_eq!(smaller(2.0_f64, 3.0, 1.5, 4.0), Ok([1.5, 4.0]));
        assert_eq!(smaller(2.0_f64, 3.0, 2.5, 4.0), Ok([2.0, 3.0]));
    }

    #[test]
    fn free_edge_negative_first_residual_has_no_root_in_the_interval() {
        // Given a plate whose residual is negative at the first sample, when the
        // search runs, then no sign change follows and the answer is the alpha
        // error: the negative-to-positive branch of the bracket test is not reached.
        let mut negative = 0_u32;
        for i in 1..=80 {
            for j in 0..=10 {
                let alpha = 0.0125 * f64::from(i);
                let nu = 0.05 * f64::from(j);
                let lo = 1.0 / (alpha * alpha);
                let hi = (alpha + 1.0 / alpha) * (alpha + 1.0 / alpha);
                let ratio = libm::exp(libm::log(hi / lo) / 64.0);
                let first = super::free_edge_f(alpha, nu, lo * ratio).unwrap();
                if first < 0.0 {
                    negative += 1;
                    let r = super::plate_k_compression_free_edge(alpha, nu);
                    assert!(
                        matches!(
                            r,
                            Err(crate::error::Error::InvalidInput { name: "alpha", .. })
                        ),
                        "alpha {alpha}, nu {nu}: {r:?}"
                    );
                }
            }
        }
        assert!(negative >= 20, "{negative}");
    }

    fn clamped_at_exact_window<T: crate::float::Float>() -> u32 {
        let mut cases = 0;
        for i in 0..400 {
            let alpha = T::from_f64(1070.0 + 0.1 * f64::from(i));
            let lo = (alpha / T::from_f64(0.7)).floor().max(T::ONE);
            let hi = (alpha / T::from_f64(0.6)).floor() + T::ONE;
            let width = (hi - lo).to_f64();
            if !(255.5..256.5).contains(&width) || cases == 3 {
                continue;
            }
            cases += 1;
            let mut best = [T::INFINITY, T::ZERO];
            let mut m = lo;
            while m <= hi {
                let k = super::clamped_k(alpha, m).unwrap();
                best = smaller(best[0], best[1], k, m).unwrap();
                m = m + T::ONE;
            }
            let [k, m] = super::plate_k_compression_clamped(alpha).unwrap();
            assert_eq!(k.to_f64().to_bits(), best[0].to_f64().to_bits());
            assert_eq!(m.to_f64().to_bits(), best[1].to_f64().to_bits());
        }
        cases
    }

    #[test]
    fn clamped_window_of_exactly_256_modes_matches_exhaustive_search() {
        // Given alpha with hi - lo exactly 256 (the limit of the narrowing loop),
        // when the coefficient is computed, then it has the bits of the
        // exhaustive minimum over the whole candidate window.
        assert_eq!(clamped_at_exact_window::<f64>(), 3);
        assert_eq!(clamped_at_exact_window::<f32>(), 3);
    }
}
