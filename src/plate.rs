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
/// # References
///
/// - Kind: derived. Method: `docs/methods/plate.md#plate_k_compression`.
/// - Timoshenko and Woinowsky-Krieger (missing), Theory of Plates and Shells: see-also; locator missing; not read.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: see-also; locator missing; not read.
/// - Status: complete.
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
/// # References
///
/// - Kind: derived. Method: `docs/methods/plate.md#plate_k_biaxial`.
/// - Timoshenko and Woinowsky-Krieger (missing), Theory of Plates and Shells: see-also; locator missing; not read.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: see-also; locator missing; not read.
/// - Status: complete.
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
/// # References
///
/// - Kind: derived. Method: `docs/methods/plate.md#plate_critical_stress`.
/// - Timoshenko and Woinowsky-Krieger (missing), Theory of Plates and Shells: see-also; locator missing; not read.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: see-also; locator missing; not read.
/// - Status: complete.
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
/// `alpha = a/b`, `k` and `m` are dimensionless. The aspect ratio must be finite and positive.
/// The result is `[k, m]`, with the integer half-wave count stored as a float. Trigonometric arguments use radians.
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
/// # References
///
/// - Kind: derived. Method: `docs/methods/plate.md#plate_k_compression_clamped`.
/// - Timoshenko and Woinowsky-Krieger (missing), Theory of Plates and Shells: see-also; locator missing; not read.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: see-also; locator missing; not read.
/// - Status: complete.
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
/// # References
///
/// - Kind: derived. Method: `docs/methods/plate.md#plate_k_compression_free_edge`.
/// - Timoshenko and Woinowsky-Krieger (missing), Theory of Plates and Shells: see-also; locator missing; not read.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: see-also; locator missing; not read.
/// - Status: complete.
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
    Covariance, Field, Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning,
    near_seam, positive_warning, range_warning, seam_result,
};

/// First-order uncertainty of both outputs `[k, m]` of a plate coefficient function.
/// Each field is available or carries a reason.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct PlateKUncertain<T> {
    /// The coefficient `k` with its standard deviation.
    pub k: Field<T>,
    /// The half-wave number `m` (a whole number: a jump at a mode crossing).
    pub m: Field<T>,
}

type Pair<T, const N: usize> = [Result<Propagated<T, N>, UncertainError>; 2];

fn field<T, const N: usize>(r: Result<Propagated<T, N>, UncertainError>) -> Field<T> {
    match r {
        Ok(done) => Ok(done.output),
        Err(UncertainError::Unavailable(u)) => Err(u),
        Err(_) => Err(Unavailable {
            reason: "the standard deviation is not available",
        }),
    }
}

fn pair_fields<T, const N: usize>(pair: Pair<T, N>) -> PlateKUncertain<T> {
    let [k, m] = pair;
    PlateKUncertain {
        k: field(k),
        m: field(m),
    }
}

fn pair_propagated<T, const N: usize>(
    pair: Result<Pair<T, N>, UncertainError>,
) -> Result<[Propagated<T, N>; 2], UncertainError> {
    let [k, m] = pair?;
    Ok([k?, m?])
}

/// `k` and `m` from the gradient of the selected mode. At a mode crossing within two standard
/// deviations `k` is continuous with a slope change (a corner, step 0) and `m` jumps by one, so
/// `m` is unavailable. Away from a crossing `m` is constant: standard deviation 0.
fn k_and_m<T: Float, const N: usize>(
    covariance: &Covariance<N>,
    plain: [T; 2],
    own: [f64; N],
    crossing: Option<[f64; N]>,
    warning: Option<Warning>,
    full_gradient: bool,
) -> Pair<T, N> {
    let [k, m] = plain;
    let k_result = match crossing {
        Some(other) => seam_result(
            covariance,
            k,
            [own, other],
            0.0,
            0.0,
            "alpha",
            full_gradient,
        ),
        None => covariance.finish(k, own, warning, full_gradient),
    };
    let m_result = if crossing.is_some() {
        Err(UncertainError::Unavailable(Unavailable {
            reason: "m: the half-wave number jumps within two standard deviations of a mode crossing",
        }))
    } else {
        covariance.finish(m, [0.0; N], warning, full_gradient)
    };
    [k_result, m_result]
}

/// The mode next to the selected one in the pair of candidates `m0 = max(floor(x), 1)`, `m0 + 1`.
fn other_mode(selected: f64, x: f64) -> f64 {
    if selected.to_bits() == (libm::floor(x).max(1.0) + 1.0).to_bits() {
        selected - 1.0
    } else {
        selected + 1.0
    }
}

fn compression_uncertainty<T: Float>(
    values: [T; 1],
    deviations: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
    full_gradient: bool,
) -> Result<Pair<T, 1>, UncertainError> {
    let covariance = Covariance::new(deviations, correlation, ["alpha"])?;
    let [alpha_t] = values;
    let plain = plate_k_compression(alpha_t)?;
    let alpha = alpha_t.to_f64();
    let candidate = |m: f64| {
        let v = m / alpha + alpha / m;
        (v * v, [2.0 * v * (1.0 / m - m / (alpha * alpha))])
    };
    let selected = plain[1].to_f64();
    let (k_own, own) = candidate(selected);
    let (k_other, other) = candidate(other_mode(selected, alpha));
    let crossing = near_seam(&covariance, k_own - k_other, [own[0] - other[0]]).then_some(other);
    let warning = positive_warning(values, deviations, ["alpha"]);
    Ok(k_and_m(
        &covariance,
        plain,
        own,
        crossing,
        warning,
        full_gradient,
    ))
}

/// First-order uncertainty for both outputs of [`plate_k_compression`].
///
/// # Usage
/// `alpha` is the aspect ratio. Two neighbouring half-wave numbers give the same `k` at
/// `alpha = sqrt(m (m + 1))`: `k` has a corner there (the result carries the `near_limit` warning
/// and the larger of the two one-sided standard deviations) and `m` jumps, so `m` is unavailable
/// within two standard deviations of a crossing. Elsewhere `m` has standard deviation 0.
/// # Errors
/// Plain input errors or invalid standard deviations. A field is unavailable with a reason.
/// # References
///
/// Same method as `plate_k_compression`; see its References.
///
/// # Arithmetic
/// The values have the bits of the plain result; derivatives use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`plate_k_compression`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::{plate::plate_k_compression_u, uncertain::Measured};
/// assert!(plate_k_compression_u(Measured::exact(1.0_f32)).is_ok());
/// ```
pub fn plate_k_compression_u<T: Float>(
    alpha: Measured<T>,
) -> Result<PlateKUncertain<T>, UncertainError> {
    compression_uncertainty([alpha.value()], [alpha.std_dev()], None, false).map(pair_fields)
}

/// First-order uncertainty for both outputs of [`plate_k_compression`] with the full gradient.
///
/// # Usage
/// Takes arrays of values and standard deviations and an optional correlation matrix. The gradient
/// holds the partial derivative of every input, also of an exact input.
/// # Errors
/// A matrix that is not symmetric, has a diagonal other than 1 or is not positive semidefinite;
/// plain input errors; invalid standard deviations; `m` unavailable at a mode crossing.
/// # References
///
/// Same method as `plate_k_compression`; see its References.
///
/// # Arithmetic
/// The values have the bits of the plain result; derivatives use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`plate_k_compression_u`]: one `Measured` argument for each input.
/// # Examples
/// ```
/// use ricemath_stability::plate::plate_k_compression_propagate;
/// assert!(plate_k_compression_propagate([1.0_f32], [0.0_f32], None).is_ok());
/// ```
pub fn plate_k_compression_propagate<T: Float>(
    values: [T; 1],
    deviations: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<[Propagated<T, 1>; 2], UncertainError> {
    pair_propagated(compression_uncertainty(
        values,
        deviations,
        correlation,
        true,
    ))
}

fn biaxial_uncertainty<T: Float>(
    values: [T; 2],
    deviations: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
    full_gradient: bool,
) -> Result<Pair<T, 2>, UncertainError> {
    let names = ["alpha", "phi"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [alpha_t, phi_t] = values;
    let plain = plate_k_biaxial(alpha_t, phi_t)?;
    let [alpha, phi] = values.map(Float::to_f64);
    let candidate = |m: f64| -> Option<(f64, [f64; 2])> {
        let mu = (m / alpha) * (m / alpha);
        let den = mu + phi;
        if den <= 0.0 {
            return None;
        }
        let s = mu + 1.0;
        let dk_dmu = s * (mu + 2.0 * phi - 1.0) / (den * den);
        Some((
            s * s / den,
            [dk_dmu * (-2.0 * mu / alpha), -s * s / (den * den)],
        ))
    };
    let selected = plain[1].to_f64();
    let x = alpha * libm::sqrt((1.0 - 2.0 * phi).max(0.0));
    let (k_own, own) = candidate(selected).ok_or(UncertainError::Unavailable(Unavailable {
        reason: "alpha: the selected mode has a zero denominator",
    }))?;
    let crossing = candidate(other_mode(selected, x)).and_then(|(k_other, other)| {
        near_seam(
            &covariance,
            k_own - k_other,
            [own[0] - other[0], own[1] - other[1]],
        )
        .then_some(other)
    });
    let warning = positive_warning([alpha_t], [deviations[0]], ["alpha"]).or_else(|| {
        range_warning(
            [phi_t],
            [deviations[1]],
            ["phi"],
            [(f64::NEG_INFINITY, 2.0, false)],
        )
    });
    Ok(k_and_m(
        &covariance,
        plain,
        own,
        crossing,
        warning,
        full_gradient,
    ))
}

/// First-order uncertainty for both outputs of [`plate_k_biaxial`].
///
/// # Usage
/// `alpha` is the aspect ratio and `phi` the stress ratio. At a crossing of two neighbouring
/// half-wave numbers `k` has a corner (the `near_limit` warning, the larger one-sided standard
/// deviation) and `m` jumps, so `m` is unavailable within two standard deviations of it. A
/// two-standard-deviation interval of `phi` above 2 gives the `near_limit` warning.
/// # Errors
/// Plain input errors or invalid standard deviations. A field is unavailable with a reason.
/// # References
///
/// Same method as `plate_k_biaxial`; see its References.
///
/// # Arithmetic
/// The values have the bits of the plain result; derivatives use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`plate_k_biaxial`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::{plate::plate_k_biaxial_u, uncertain::Measured};
/// assert!(plate_k_biaxial_u(Measured::exact(1.0_f32), Measured::exact(0.5)).is_ok());
/// ```
pub fn plate_k_biaxial_u<T: Float>(
    alpha: Measured<T>,
    phi: Measured<T>,
) -> Result<PlateKUncertain<T>, UncertainError> {
    biaxial_uncertainty(
        [alpha.value(), phi.value()],
        [alpha.std_dev(), phi.std_dev()],
        None,
        false,
    )
    .map(pair_fields)
}

/// First-order uncertainty for both outputs of [`plate_k_biaxial`] with the full gradient.
///
/// # Usage
/// Takes arrays of values and standard deviations in the plain argument order and an optional
/// correlation matrix. The gradient holds the partial derivative of every input.
/// # Errors
/// A matrix that is not symmetric, has a diagonal other than 1 or is not positive semidefinite;
/// plain input errors; invalid standard deviations; `m` unavailable at a mode crossing.
/// # References
///
/// Same method as `plate_k_biaxial`; see its References.
///
/// # Arithmetic
/// The values have the bits of the plain result; derivatives use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`plate_k_biaxial_u`]: one `Measured` argument for each input.
/// # Examples
/// ```
/// use ricemath_stability::plate::plate_k_biaxial_propagate;
/// assert!(plate_k_biaxial_propagate([1.0_f32, 0.5], [0.0_f32; 2], None).is_ok());
/// ```
pub fn plate_k_biaxial_propagate<T: Float>(
    values: [T; 2],
    deviations: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<[Propagated<T, 2>; 2], UncertainError> {
    pair_propagated(biaxial_uncertainty(values, deviations, correlation, true))
}

/// The root `z` of the clamped-edge eigen-equation at `q`, in f64.
fn clamped_z(q: f64) -> Result<f64, Error> {
    crate::solve::bisect(
        |z: f64| {
            let r = libm::hypot(z, core::f64::consts::SQRT_2 * q);
            -(z / r * libm::sin(z) + libm::tanh(r) * libm::cos(z))
        },
        core::f64::consts::FRAC_PI_2,
        core::f64::consts::PI,
    )
}

/// `k_m(alpha)` and its slope in `alpha` for the clamped-edge mode `m`, from the implicit
/// derivative of `H(z, q) = z/r sin z + tanh(r) cos z = 0` with `r = sqrt(z^2 + 2 q^2)`.
fn clamped_k_slope(alpha: f64, m: f64) -> Result<(f64, f64), Error> {
    let pi = core::f64::consts::PI;
    let q = m * pi / (2.0 * alpha);
    let z = clamped_z(q)?;
    let r = libm::hypot(z, core::f64::consts::SQRT_2 * q);
    let (sin_z, cos_z, th) = (libm::sin(z), libm::cos(z), libm::tanh(r));
    let sech2 = 1.0 - th * th;
    let h_z = 2.0 * q * q / (r * r * r) * sin_z + (z / r) * cos_z * (1.0 + sech2) - th * sin_z;
    let h_q = -2.0 * z * q / (r * r * r) * sin_z + sech2 * (2.0 * q / r) * cos_z;
    let z_q = -h_q / h_z;
    let v = (2.0 / pi) * (z * z / q + q);
    let v_q = (2.0 / pi) * (2.0 * z * z_q / q - z * z / (q * q) + 1.0);
    Ok((v * v, 2.0 * v * v_q * (-q / alpha)))
}

fn clamped_uncertainty<T: Float>(
    values: [T; 1],
    deviations: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
    full_gradient: bool,
) -> Result<Pair<T, 1>, UncertainError> {
    let covariance = Covariance::new(deviations, correlation, ["alpha"])?;
    let [alpha_t] = values;
    let plain = plate_k_compression_clamped(alpha_t)?;
    let alpha = alpha_t.to_f64();
    let selected = plain[1].to_f64();
    let (k_own, slope) = clamped_k_slope(alpha, selected)?;
    let own = [slope];
    let mut crossing: Option<[f64; 1]> = None;
    if deviations[0] > T::ZERO {
        let mut widest = 0.0;
        for other_m in [selected - 1.0, selected + 1.0] {
            if other_m < 1.0 {
                continue;
            }
            let (k_other, slope_other) = clamped_k_slope(alpha, other_m)?;
            if near_seam(&covariance, k_own - k_other, [slope - slope_other]) {
                let width = covariance.deviation([slope_other]);
                if crossing.is_none() || width > widest {
                    widest = width;
                    crossing = Some([slope_other]);
                }
            }
        }
    }
    let warning = positive_warning(values, deviations, ["alpha"]);
    Ok(k_and_m(
        &covariance,
        plain,
        own,
        crossing,
        warning,
        full_gradient,
    ))
}

/// First-order uncertainty for both outputs of [`plate_k_compression_clamped`].
///
/// # Usage
/// Derivatives use the implicit derivative of the eigen-equation of each mode, not of the root
/// search. At a crossing of two neighbouring modes `k` has a corner (the `near_limit` warning,
/// the larger one-sided standard deviation) and `m` jumps, so `m` is unavailable within two
/// standard deviations of it. Elsewhere `m` has standard deviation 0.
/// # Errors
/// Plain input errors or invalid standard deviations. A field is unavailable with a reason.
/// # References
///
/// Same method as `plate_k_compression_clamped`; see its References.
///
/// # Arithmetic
/// The values have the bits of the plain result; derivatives use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`plate_k_compression_clamped`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::{plate::plate_k_compression_clamped_u, uncertain::Measured};
/// assert!(plate_k_compression_clamped_u(Measured::exact(1.0_f32)).is_ok());
/// ```
pub fn plate_k_compression_clamped_u<T: Float>(
    alpha: Measured<T>,
) -> Result<PlateKUncertain<T>, UncertainError> {
    clamped_uncertainty([alpha.value()], [alpha.std_dev()], None, false).map(pair_fields)
}

/// First-order uncertainty for both outputs of [`plate_k_compression_clamped`] with the full gradient.
///
/// # Usage
/// Takes arrays of values and standard deviations and an optional correlation matrix. The gradient
/// holds the partial derivative of every input, also of an exact input.
/// # Errors
/// A matrix that is not symmetric, has a diagonal other than 1 or is not positive semidefinite;
/// plain input errors; invalid standard deviations; `m` unavailable at a mode crossing.
/// # References
///
/// Same method as `plate_k_compression_clamped`; see its References.
///
/// # Arithmetic
/// The values have the bits of the plain result; derivatives use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`plate_k_compression_clamped_u`]: one `Measured` argument for each input.
/// # Examples
/// ```
/// use ricemath_stability::plate::plate_k_compression_clamped_propagate;
/// assert!(plate_k_compression_clamped_propagate([1.0_f32], [0.0_f32], None).is_ok());
/// ```
pub fn plate_k_compression_clamped_propagate<T: Float>(
    values: [T; 1],
    deviations: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<[Propagated<T, 1>; 2], UncertainError> {
    pair_propagated(clamped_uncertainty(values, deviations, correlation, true))
}

fn free_edge_uncertainty<T: Float>(
    values: [T; 2],
    deviations: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
    full_gradient: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let covariance = Covariance::new(deviations, correlation, ["alpha", "nu"])?;
    let [alpha_t, nu_t] = values;
    let value = plate_k_compression_free_edge(alpha_t, nu_t)?;
    let [alpha, nu] = values.map(Float::to_f64);
    let pi = core::f64::consts::PI;
    let k = value.to_f64();
    let q = pi / alpha;
    let s = pi * libm::sqrt(k);
    let a = libm::sqrt(s * q + q * q);
    let b = libm::sqrt(s * q - q * q);
    let (u, v) = (a * a - nu * q * q, b * b + nu * q * q);
    let t = libm::tanh(a);
    let sech2 = 1.0 - t * t;
    let (sin_b, cos_b) = (libm::sin(b), libm::cos(b));
    // Residual F(a, b, q, nu) = b u^2 tanh(a) cos(b) - a v^2 sin(b); a, b depend on (k, q).
    let f_a = b * cos_b * (4.0 * a * u * t + u * u * sech2) - v * v * sin_b;
    let f_b = u * u * t * (cos_b - b * sin_b) - 4.0 * a * b * v * sin_b - a * v * v * cos_b;
    let f_q = -4.0 * nu * q * (u * b * t * cos_b + a * v * sin_b);
    let f_nu = -2.0 * q * q * (u * b * t * cos_b + a * v * sin_b);
    let s_k = s / (2.0 * k);
    let f_k = f_a * q * s_k / (2.0 * a) + f_b * q * s_k / (2.0 * b);
    let f_alpha =
        (f_a * (s + 2.0 * q) / (2.0 * a) + f_b * (s - 2.0 * q) / (2.0 * b) + f_q) * (-q / alpha);
    let warning = positive_warning([alpha_t], [deviations[0]], ["alpha"])
        .or_else(|| range_warning([nu_t], [deviations[1]], ["nu"], [(0.0, 0.5, false)]));
    covariance.finish(value, [-f_alpha / f_k, -f_nu / f_k], warning, full_gradient)
}

/// First-order uncertainty for [`plate_k_compression_free_edge`].
///
/// # Usage
/// `k` is the lowest root of the eigen-equation; the derivative is the implicit derivative of that
/// equation at the root, never a derivative of the search. The root has no seam: a lost root is an
/// error of the plain call. A two-standard-deviation interval of `nu` outside `[0, 1/2]` gives
/// the `near_limit` warning.
/// # Errors
/// Plain input errors, invalid standard deviations, or a nonfinite derivative.
/// # References
///
/// Same method as `plate_k_compression_free_edge`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`plate_k_compression_free_edge`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::{plate::plate_k_compression_free_edge_u, uncertain::Measured};
/// assert!(plate_k_compression_free_edge_u(Measured::exact(1.0_f32), Measured::exact(0.3)).is_ok());
/// ```
pub fn plate_k_compression_free_edge_u<T: Float>(
    alpha: Measured<T>,
    nu: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    free_edge_uncertainty(
        [alpha.value(), nu.value()],
        [alpha.std_dev(), nu.std_dev()],
        None,
        false,
    )
    .map(|p| p.output)
}

/// First-order uncertainty for [`plate_k_compression_free_edge`] with the full gradient.
///
/// # Usage
/// Takes arrays of values and standard deviations in the plain argument order and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an exact input.
/// # Errors
/// A matrix that is not symmetric, has a diagonal other than 1 or is not positive semidefinite;
/// plain input errors; invalid standard deviations; a nonfinite derivative.
/// # References
///
/// Same method as `plate_k_compression_free_edge`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`plate_k_compression_free_edge_u`]: one `Measured` argument for each input.
/// # Examples
/// ```
/// use ricemath_stability::plate::plate_k_compression_free_edge_propagate;
/// assert!(plate_k_compression_free_edge_propagate([1.0_f32, 0.3], [0.0_f32; 2], None).is_ok());
/// ```
pub fn plate_k_compression_free_edge_propagate<T: Float>(
    values: [T; 2],
    deviations: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    free_edge_uncertainty(values, deviations, correlation, true)
}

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
/// # References
///
/// Same method as `plate_critical_stress`; see its References.
///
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
/// # References
///
/// Same method as `plate_critical_stress`; see its References.
///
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

#[rustfmt::skip]
#[path = "generated/plate.rs"]
mod forms;
pub use forms::*;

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
