//! The error type of every function, and the shared input checks.
//!
//! Design point D3 (`PLAN.md`). A function checks its inputs first, in the order of its
//! arguments, and computes nothing before they pass. The first input that fails is the name
//! in the error.

use core::fmt;

use crate::float::Float;

/// Why a function gave no result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: NaN, infinite, or outside its domain.
    InvalidInput {
        /// The name of the argument (for example `"e"`, `"slenderness"`, `"sigma"`).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The inputs are valid, but the result overflows the type or is not finite in it.
    NotFinite,
    /// A root search did not end in its stated number of steps.
    NotConverged {
        /// The number of steps that were made.
        steps: u32,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NotFinite => write!(f, "the result is not finite in the type"),
            Self::NotConverged { steps } => write!(f, "no convergence after {steps} steps"),
        }
    }
}

impl core::error::Error for Error {}

/// The error of an argument that is not valid.
pub(crate) fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// Checks that `v` is finite.
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
}

/// Checks that `v` is finite and greater than 0.
pub(crate) fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    check_finite(name, v)?;
    if v > T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and greater than 0"))
    }
}

/// Checks that `v` is finite and not negative.
pub(crate) fn check_nonnegative<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    check_finite(name, v)?;
    if v >= T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and not negative"))
    }
}

/// Gives `v` when it is finite, else [`Error::NotFinite`].
pub(crate) fn finite<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Error::NotFinite)
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, check_finite, check_nonnegative, check_positive, finite};

    #[test]
    fn checks() {
        assert_eq!(check_finite("t", 1.0_f64), Ok(()));
        assert!(matches!(
            check_finite("t", f64::NAN),
            Err(Error::InvalidInput { name: "t", .. })
        ));
        assert!(check_finite("t", f32::INFINITY).is_err());
        assert_eq!(check_positive("e", 2.0_f64), Ok(()));
        assert!(check_positive("e", 0.0_f64).is_err());
        assert!(check_positive("e", f32::INFINITY).is_err());
        assert_eq!(check_nonnegative("ecc", 0.0_f32), Ok(()));
        assert!(matches!(
            check_nonnegative("ecc", -1e-30_f64),
            Err(Error::InvalidInput { name: "ecc", .. })
        ));
        assert!(check_nonnegative("ecc", f64::NAN).is_err());
        assert_eq!(finite(2.0_f32), Ok(2.0));
        assert_eq!(finite(f64::INFINITY), Err(Error::NotFinite));
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "e",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input e: x");
        assert_eq!(
            Error::NotFinite.to_string(),
            "the result is not finite in the type"
        );
        assert_eq!(
            Error::NotConverged { steps: 9 }.to_string(),
            "no convergence after 9 steps"
        );
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
