//! Batch functions: slices in, slices out.
//!
//! Each `<name>_batch` gives for every lane the same bits, or the same [`Error`], as the scalar
//! function `<name>`. A lane with a bad input does not stop the other lanes. The functions were
//! chosen because their main work is a fixed sequence of arithmetic. The other functions search
//! with an early stop, or spend their time in `sin`, `cos` or `exp`, and gain little.

mod kernel;

use core::fmt;

use crate::error::Error;
use crate::float::Float;

/// The error of a batch call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// An input slice and the output slice do not have the same length. Nothing is written.
    LengthMismatch {
        /// The length of the first input slice.
        expected: usize,
        /// The length of the slice that differs.
        found: usize,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch { expected, found } => {
                write!(f, "slice length {found} differs from {expected}")
            }
        }
    }
}

impl core::error::Error for BatchError {}

/// The name of the kernel in use: `"scalar"`.
#[must_use]
pub fn batch_kernel() -> &'static str {
    "scalar"
}

fn same(expected: usize, found: usize) -> Result<(), BatchError> {
    if expected == found {
        Ok(())
    } else {
        Err(BatchError::LengthMismatch { expected, found })
    }
}

/// [`euler_load`](crate::euler_load) for each lane.
///
/// ```
/// use ricemath_stability::{euler_load, euler_load_batch};
/// let mut out = [Ok(0.0_f64); 2];
/// euler_load_batch(&[2e5, 2e5], &[1e6, 1e6], &[3000.0, -1.0], &mut out).unwrap();
/// assert_eq!(out[0], euler_load(2e5, 1e6, 3000.0));
/// assert!(out[1].is_err());
/// ```
///
/// # Errors
/// [`BatchError::LengthMismatch`] when a slice length differs from the length of `e`. The error
/// of a lane is in its element of `out`.
pub fn euler_load_batch<T: Float>(
    e: &[T],
    i: &[T],
    l_eff: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    same(e.len(), i.len())?;
    same(e.len(), l_eff.len())?;
    same(e.len(), out.len())?;
    kernel::run3(e, i, l_eff, out, crate::euler::euler_load::<T>);
    Ok(())
}

/// [`euler_stress`](crate::euler_stress) for each lane.
///
/// ```
/// use ricemath_stability::{euler_stress, euler_stress_batch};
/// let mut out = [Ok(0.0_f64); 1];
/// euler_stress_batch(&[2e5], &[100.0], &mut out).unwrap();
/// assert_eq!(out[0], euler_stress(2e5, 100.0));
/// ```
///
/// # Errors
/// [`BatchError::LengthMismatch`] when a slice length differs from the length of `e`. The error
/// of a lane is in its element of `out`.
pub fn euler_stress_batch<T: Float>(
    e: &[T],
    slenderness: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    same(e.len(), slenderness.len())?;
    same(e.len(), out.len())?;
    kernel::run2(e, slenderness, out, crate::euler::euler_stress::<T>);
    Ok(())
}

/// [`euler_slenderness`](crate::euler_slenderness) for each lane.
///
/// ```
/// use ricemath_stability::{euler_slenderness, euler_slenderness_batch};
/// let mut out = [Ok(0.0_f64); 1];
/// euler_slenderness_batch(&[2e5], &[250.0], &mut out).unwrap();
/// assert_eq!(out[0], euler_slenderness(2e5, 250.0));
/// ```
///
/// # Errors
/// [`BatchError::LengthMismatch`] when a slice length differs from the length of `e`. The error
/// of a lane is in its element of `out`.
pub fn euler_slenderness_batch<T: Float>(
    e: &[T],
    stress: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    same(e.len(), stress.len())?;
    same(e.len(), out.len())?;
    kernel::run2(e, stress, out, crate::euler::euler_slenderness::<T>);
    Ok(())
}
