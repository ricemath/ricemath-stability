//! Batch functions: slices in, slices out.
//!
//! Each `<name>_batch` gives for every lane the same bits, or the same [`Error`], as the scalar
//! function `<name>`. A lane with a bad input does not stop the other lanes. The functions were
//! chosen because their main work is a fixed sequence of arithmetic. The other functions search
//! with an early stop, or spend their time in `sin`, `cos` or `exp`, and gain little.

mod kernel;

pub(crate) use kernel::Op;
#[cfg(all(feature = "simd", target_arch = "aarch64"))]
pub(crate) use kernel::lane;
pub(crate) use kernel::{LOAD, SLENDERNESS, STRESS};

use core::fmt;

use crate::error::{Error, check_positive};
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

/// Tells you the name of the code that runs the batch functions: `scalar`, `avx2` or `neon`.
///
/// The name of the kernel in use: `"avx2"`, `"neon"` or `"scalar"`.
///
/// # Usage
///
/// Use it to see which code runs the batch functions.
///
/// # Examples
///
/// ```
/// assert!(["scalar", "avx2", "neon"].contains(&ricemath_stability::batch_kernel()));
/// ```
///
/// # How it fits
///
/// It names the code that runs [`crate::euler_load_batch`], [`crate::euler_stress_batch`] and [`crate::euler_slenderness_batch`]. [`crate::batch_force_scalar`] changes it for tests. The kernels use [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data) instructions.
///
/// # See also
///
/// [`euler_load_batch`](crate::euler_load_batch)
/// # References
///
/// - Kind: definition. Method: `docs/methods/batch.md#batch_kernel`.
/// - Status: complete.
#[must_use]
pub fn batch_kernel() -> &'static str {
    crate::simd::name().unwrap_or("scalar")
}

/// Forces the scalar batch code for tests when `on` is true. When it is false, the processor selects the code. Without `simd`, this has no effect.
///
/// Forces the scalar kernel (`true`) or lets the processor decide (`false`). A hook for tests.
///
/// Without the feature `simd` it has no effect.
///
/// # Usage
///
/// Use it to compare the scalar and processor-selected batch kernels in tests.
///
/// # Examples
///
/// ```
/// use ricemath_stability::{batch_force_scalar, batch_kernel};
/// batch_force_scalar(true);
/// assert_eq!(batch_kernel(), "scalar");
/// batch_force_scalar(false);
/// ```
///
/// # How it fits
///
/// [`crate::batch_kernel`] shows the effect of this switch. It changes which code runs [`crate::euler_load_batch`] and the other two batch functions, and not their results.
///
/// # See also
///
/// [`batch_kernel`]
/// # References
///
/// - Kind: definition. Method: `docs/methods/batch.md#batch_force_scalar`.
/// - Status: complete.
#[doc(hidden)]
pub fn batch_force_scalar(on: bool) {
    crate::simd::force_scalar(on);
}

fn same(expected: usize, found: usize) -> Result<(), BatchError> {
    if expected == found {
        Ok(())
    } else {
        Err(BatchError::LengthMismatch { expected, found })
    }
}

/// Runs `euler_load` on each lane of three slices. Each lane has the same bits as the single call. Use it for many inputs at once.
///
/// [`euler_load`](crate::euler_load) for each lane.
///
/// # Usage
///
/// Use it to find the critical load of many columns in one call.
///
/// # Examples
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
///
/// [`BatchError::LengthMismatch`] when a length differs from that of `e`. A lane error is in `out`.
/// # How it fits
///
/// Use it in place of a loop over [`crate::euler_load`]. [`crate::batch_kernel`] tells you which code runs. The kernels use [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data) instructions when the feature `simd` is on.
///
/// # See also
///
/// [`euler_load`](crate::euler_load).
/// # References
///
/// Same method as `euler_load`; see its References.
pub fn euler_load_batch<T: Float>(
    e: &[T],
    i: &[T],
    l_eff: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    same(e.len(), i.len())?;
    same(e.len(), l_eff.len())?;
    same(e.len(), out.len())?;
    kernel::run_op(
        LOAD,
        [e, i, l_eff],
        out,
        |a, b, c| {
            check_positive("e", a)?;
            check_positive("i", b)?;
            check_positive("l_eff", c)
        },
        crate::euler::euler_load,
    );
    Ok(())
}

/// Runs `euler_stress` on each lane of two slices. Each lane has the same bits as the single call. Use it for many inputs at once.
///
/// [`euler_stress`](crate::euler_stress) for each lane.
///
/// # Usage
///
/// Use it to find the critical stress of many slendernesses in one call.
///
/// # Examples
///
/// ```
/// use ricemath_stability::{euler_stress, euler_stress_batch};
/// let mut out = [Ok(0.0_f64); 1];
/// euler_stress_batch(&[2e5], &[100.0], &mut out).unwrap();
/// assert_eq!(out[0], euler_stress(2e5, 100.0));
/// ```
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] when a length differs from that of `e`. A lane error is in `out`.
/// # How it fits
///
/// Use it in place of a loop over [`crate::euler_stress`]. [`crate::batch_kernel`] tells you which code runs. The kernels use [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data) instructions when the feature `simd` is on.
///
/// # See also
///
/// [`euler_stress`](crate::euler_stress).
/// # References
///
/// Same method as `euler_stress`; see its References.
pub fn euler_stress_batch<T: Float>(
    e: &[T],
    slenderness: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    same(e.len(), slenderness.len())?;
    same(e.len(), out.len())?;
    kernel::run_op(
        STRESS,
        [e, slenderness, slenderness],
        out,
        |a, b, _| {
            check_positive("e", a)?;
            check_positive("slenderness", b)
        },
        |a, b, _| crate::euler::euler_stress(a, b),
    );
    Ok(())
}

/// Runs `euler_slenderness` on each lane of two slices. Each lane has the same bits as the single call. Use it for many inputs at once.
///
/// [`euler_slenderness`](crate::euler_slenderness) for each lane.
///
/// # Usage
///
/// Use it to find the slenderness of many target stresses in one call.
///
/// # Examples
///
/// ```
/// use ricemath_stability::{euler_slenderness, euler_slenderness_batch};
/// let mut out = [Ok(0.0_f64); 1];
/// euler_slenderness_batch(&[2e5], &[250.0], &mut out).unwrap();
/// assert_eq!(out[0], euler_slenderness(2e5, 250.0));
/// ```
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] when a length differs from that of `e`. A lane error is in `out`.
/// # How it fits
///
/// Use it in place of a loop over [`crate::euler_slenderness`]. [`crate::batch_kernel`] tells you which code runs. The kernels use [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data) instructions when the feature `simd` is on.
///
/// # See also
///
/// [`euler_slenderness`](crate::euler_slenderness).
/// # References
///
/// Same method as `euler_slenderness`; see its References.
pub fn euler_slenderness_batch<T: Float>(
    e: &[T],
    stress: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    same(e.len(), stress.len())?;
    same(e.len(), out.len())?;
    kernel::run_op(
        SLENDERNESS,
        [e, stress, stress],
        out,
        |a, b, _| {
            check_positive("e", a)?;
            check_positive("stress", b)
        },
        |a, b, _| crate::euler::euler_slenderness(a, b),
    );
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;
