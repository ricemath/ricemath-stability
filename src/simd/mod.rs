//! The SIMD kernels of the batch functions (feature `simd`). The scalar functions are the
//! definition: a kernel gives the same bits for each lane.

#[cfg(all(feature = "simd", target_arch = "x86_64"))]
mod x86_64;

#[cfg(all(feature = "simd", target_arch = "aarch64"))]
mod aarch64;
#[cfg(all(feature = "simd", target_arch = "aarch64"))]
use aarch64 as arch;
#[cfg(all(feature = "simd", target_arch = "x86_64"))]
use x86_64 as arch;

use core::sync::atomic::{AtomicBool, Ordering};

use crate::batch::Op;

static FORCE_SCALAR: AtomicBool = AtomicBool::new(false);

/// Forces the scalar kernel (`true`) or lets the processor decide (`false`).
pub(crate) fn force_scalar(on: bool) {
    FORCE_SCALAR.store(on, Ordering::Relaxed);
}

/// The name of the SIMD kernel in use, or `None`.
pub(crate) fn name() -> Option<&'static str> {
    if FORCE_SCALAR.load(Ordering::Relaxed) {
        return None;
    }
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    if x86_64::available() {
        return Some("avx2");
    }
    #[cfg(all(feature = "simd", target_arch = "aarch64"))]
    {
        Some("neon")
    }
    #[cfg(not(all(feature = "simd", target_arch = "aarch64")))]
    None
}

/// The raw results of `op` in `f64`: `false` when no SIMD kernel runs.
pub(crate) fn vector_f64(op: Op, a: &[f64], b: &[f64], c: &[f64], out: &mut [f64]) -> bool {
    #[cfg(all(feature = "simd", any(target_arch = "x86_64", target_arch = "aarch64")))]
    if name().is_some() {
        arch::run_f64(op, a, b, c, out);
        return true;
    }
    let _ = (op, a, b, c, out);
    false
}

/// The raw results of `op` in `f32`: `false` when no SIMD kernel runs.
pub(crate) fn vector_f32(op: Op, a: &[f32], b: &[f32], c: &[f32], out: &mut [f32]) -> bool {
    #[cfg(all(feature = "simd", any(target_arch = "x86_64", target_arch = "aarch64")))]
    if name().is_some() {
        arch::run_f32(op, a, b, c, out);
        return true;
    }
    let _ = (op, a, b, c, out);
    false
}
