//! First-order uncertainty propagation, with optional input correlations.
//!
//! Plain APIs remain independent of this module. Standard deviations have the units of
//! their inputs. Derivatives and covariance arithmetic use `f64`, then round once to `T`.
use crate::{Error, Float};
use core::fmt;

pub use num_core::Fraction;
/// The measured-value types are shared by the ricemath libraries.
pub use num_core::measured::{Field, Measured, Uncertain, Unavailable, Warning, WarningKind};

/// Errors specific to uncertain calls; the plain error type is unchanged.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum UncertainError {
    /// An input standard deviation is invalid.
    BadStdDev {
        /// Input name; empty when constructed independently.
        input: &'static str,
    },
    /// Correlations do not form a valid correlation matrix.
    BadCorrelation {
        /// The failed matrix requirement.
        reason: &'static str,
    },
    /// A single output has no valid first-order uncertainty.
    Unavailable(Unavailable),
    /// The corresponding plain function failed.
    Plain(Error),
}
impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => f.write_str("std_dev is negative, infinite or NaN"),
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(reason) => reason.fmt(f),
            Self::Plain(error) => error.fmt(f),
        }
    }
}
impl From<num_core::measured::UncertainError> for UncertainError {
    fn from(error: num_core::measured::UncertainError) -> Self {
        use num_core::measured::UncertainError as Shared;
        match error {
            Shared::BadStdDev { input } => Self::BadStdDev { input },
            Shared::BadCorrelation { reason } => Self::BadCorrelation { reason },
            Shared::Unavailable(reason) => Self::Unavailable(reason),
            // The shared enum is non_exhaustive; a later variant has no local peer.
            _ => Self::BadStdDev { input: "" },
        }
    }
}
impl From<Error> for UncertainError {
    fn from(error: Error) -> Self {
        Self::Plain(error)
    }
}
/// A single output and its full gradient, including derivatives of exact inputs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// The output and uncertainty.
    pub output: Uncertain<T>,
    /// Partial derivatives in plain argument order.
    pub gradient: [T; N],
}

/// Validated covariance in dimensionless correlation-factor form.
pub(crate) struct Covariance<const N: usize> {
    factor: [[f64; N]; N],
    deviations: [f64; N],
}
impl<const N: usize> Covariance<N> {
    pub(crate) fn new<T: Float>(
        deviations: [T; N],
        correlation: Option<[[T; N]; N]>,
        names: [&'static str; N],
    ) -> Result<Self, UncertainError> {
        for (u, input) in deviations.iter().zip(names) {
            if !u.is_finite() || *u < T::ZERO {
                return Err(UncertainError::BadStdDev { input });
            }
        }
        let mut factor = [[0.0; N]; N];
        let bad = |reason| UncertainError::BadCorrelation { reason };
        if let Some(matrix) = correlation {
            // A Cholesky factor also supports singular positive semidefinite matrices.
            for (i, row) in matrix.iter().enumerate() {
                if row.get(i) != Some(&T::ONE) {
                    return Err(bad("must have diagonal 1"));
                }
                for (j, value) in row.iter().enumerate() {
                    if !value.is_finite()
                        || value.abs() > T::ONE
                        || matrix.get(j).and_then(|r| r.get(i)) != Some(value)
                    {
                        return Err(bad("must be finite and symmetric"));
                    }
                }
                for (j, value) in row.iter().take(i + 1).enumerate() {
                    let mut residual = value.to_f64();
                    if let (Some(a), Some(b)) = (factor.get(i), factor.get(j)) {
                        for (x, y) in a.iter().zip(b).take(j) {
                            residual -= x * y;
                        }
                    }
                    let pivot = factor.get(j).and_then(|r| r.get(j)).copied().unwrap_or(0.0);
                    let entry = if i == j {
                        if residual < 0.0 {
                            return Err(bad("must be positive semidefinite"));
                        }
                        libm::sqrt(residual.max(0.0))
                    } else if pivot > 0.0 {
                        residual / pivot
                    } else {
                        if residual.abs() > 0.0 {
                            return Err(bad("must be positive semidefinite"));
                        }
                        0.0
                    };
                    if let Some(target) = factor.get_mut(i).and_then(|r| r.get_mut(j)) {
                        *target = entry;
                    }
                }
            }
        } else {
            for (i, row) in factor.iter_mut().enumerate() {
                if let Some(entry) = row.get_mut(i) {
                    *entry = 1.0;
                }
            }
        }
        Ok(Self {
            factor,
            deviations: deviations.map(Float::to_f64),
        })
    }
    pub(crate) fn deviation(&self, gradient: [f64; N]) -> f64 {
        let mut products = [0.0; N];
        for ((g, u), row) in gradient.iter().zip(self.deviations).zip(self.factor) {
            if u > 0.0 {
                for (sum, factor) in products.iter_mut().zip(row) {
                    *sum += g * u * factor;
                }
            }
        }
        products.iter().fold(0.0, |norm, &v| libm::hypot(norm, v))
    }
    pub(crate) fn finish<T: Float>(
        &self,
        value: T,
        mut gradient: [f64; N],
        warning: Option<Warning>,
        full_gradient: bool,
    ) -> Result<Propagated<T, N>, UncertainError> {
        if !full_gradient {
            for (g, u) in gradient.iter_mut().zip(self.deviations) {
                if u <= 0.0 {
                    *g = 0.0;
                }
            }
        }
        let std_dev = T::from_f64(self.deviation(gradient));
        let rounded = gradient.map(T::from_f64);
        if !std_dev.is_finite() || rounded.iter().any(|x| !x.is_finite()) {
            return Err(UncertainError::Unavailable(Unavailable {
                reason: "input gradient or propagated std_dev is not finite",
            }));
        }
        Ok(Propagated {
            output: Uncertain {
                value,
                std_dev,
                warning,
            },
            gradient: rounded,
        })
    }
}
pub(crate) fn warning(input: &'static str) -> Warning {
    Warning {
        kind: WarningKind::NearLimit,
        input,
    }
}
pub(crate) fn positive_warning<T: Float, const N: usize>(
    values: [T; N],
    deviations: [T; N],
    names: [&'static str; N],
) -> Option<Warning> {
    values
        .iter()
        .zip(deviations)
        .zip(names)
        .find_map(|((&v, u), input)| {
            if u > T::ZERO && v.to_f64() - 2.0 * u.to_f64() <= 0.0 {
                Some(warning(input))
            } else {
                None
            }
        })
}

/// Warns when an input with a standard deviation leaves `[low, high]` within two deviations.
/// `open` marks an excluded upper limit.
pub(crate) fn range_warning<T: Float, const N: usize>(
    values: [T; N],
    deviations: [T; N],
    names: [&'static str; N],
    limits: [(f64, f64, bool); N],
) -> Option<Warning> {
    for (((v, u), input), (low, high, open)) in
        values.into_iter().zip(deviations).zip(names).zip(limits)
    {
        let (v, u) = (v.to_f64(), u.to_f64());
        let upper = v + 2.0 * u;
        if u > 0.0 && (v - 2.0 * u < low || upper > high || (open && upper >= high)) {
            return Some(warning(input));
        }
    }
    None
}

/// True when the seam quantity `g` lies within two of its own standard deviations of zero.
pub(crate) fn near_seam<const N: usize>(
    covariance: &Covariance<N>,
    g: f64,
    g_gradient: [f64; N],
) -> bool {
    let sigma = covariance.deviation(g_gradient);
    sigma > 0.0 && g.abs() <= 2.0 * sigma
}

/// Result at a seam: the larger side gradient, scaled so that `std_dev = u + s`.
/// A step `s` larger than `0.01 u` is a jump: the output is unavailable. The jump test uses the
/// step at the seam alone; the reported `std_dev` adds the larger of the step and `window`.
pub(crate) fn seam_result<T: Float, const N: usize>(
    covariance: &Covariance<N>,
    value: T,
    sides: [[f64; N]; 2],
    step: f64,
    window: f64,
    seam: &'static str,
    full_gradient: bool,
) -> Result<Propagated<T, N>, UncertainError> {
    let [a, b] = sides;
    // Two formulas that meet exactly differ by rounding noise only: that is no step.
    let step = if step <= 1e-12 * value.to_f64().abs() {
        0.0
    } else {
        step
    };
    let (ua, ub) = (covariance.deviation(a), covariance.deviation(b));
    let (chosen, u) = if ua >= ub { (a, ua) } else { (b, ub) };
    if !step.is_finite() || step > 0.01 * u {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "jump across a formula seam within two standard deviations",
        }));
    }
    // `window` is how far the output moves from the other side within the two-deviation window
    // when the two sides touch without a slope change; it never lowers the step.
    let step = step.max(window);
    let factor = if u > 0.0 { (u + step) / u } else { 1.0 };
    covariance.finish(
        value,
        chosen.map(|g| g * factor),
        Some(warning(seam)),
        full_gradient,
    )
}

impl core::error::Error for UncertainError {}
