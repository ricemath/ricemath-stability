//! NEON kernels: 2 lanes of `f64` or 4 lanes of `f32`.
//! Each lane follows the scalar operation order. Products use separate multiply operations.
//! There is no fused multiply-add. Tails use the scalar lane kernel.
//! This module exists only on ARM64 with the feature `simd`.

use core::arch::aarch64::{
    float32x4_t, float64x2_t, vdivq_f32, vdivq_f64, vdupq_n_f32, vdupq_n_f64, vld1q_f32, vld1q_f64,
    vmulq_f32, vmulq_f64, vsqrtq_f32, vsqrtq_f64, vst1q_f32, vst1q_f64,
};

use crate::batch::{Op, lane};
use crate::float::Float;

macro_rules! kernel {
    ($run:ident, $neon:ident, $t:ty, $v:ty, $w:expr, $set1:ident, $load:ident, $store:ident,
     $mul:ident, $div:ident, $sqrt:ident) => {
        /// Writes the lanes of `out`; NEON is present on ARM64.
        pub(super) fn $run(op: Op, a: &[$t], b: &[$t], c: &[$t], out: &mut [$t]) {
            let n = out.len() - out.len() % $w;
            let (oh, ot) = out.split_at_mut(n);
            let (ah, at) = a.split_at(n.min(a.len()));
            let (bh, bt) = b.split_at(n.min(b.len()));
            let (ch, ct) = c.split_at(n.min(c.len()));
            // SAFETY: NEON is part of the ARM64 target baseline.
            unsafe { $neon(op, ah, bh, ch, oh) };
            let tails = at.iter().zip(bt).zip(ct);
            for (o, ((&x, &y), &z)) in ot.iter_mut().zip(tails) {
                *o = lane(op, x, y, z);
            }
        }

        #[target_feature(enable = "neon")]
        unsafe fn $neon(op: Op, a: &[$t], b: &[$t], c: &[$t], out: &mut [$t]) {
            let pi: $v = $set1(<$t as Float>::PI);
            let lanes = out.chunks_exact_mut($w).zip(a.chunks_exact($w));
            for ((o, x), (y, z)) in lanes.zip(b.chunks_exact($w).zip(c.chunks_exact($w))) {
                // SAFETY: each chunk holds `$w` values, the size of one vector.
                let x = unsafe { $load(x.as_ptr()) };
                // SAFETY: as above.
                let y = unsafe { $load(y.as_ptr()) };
                // SAFETY: as above.
                let z = unsafe { $load(z.as_ptr()) };
                let r: $v = match op {
                    crate::batch::LOAD => {
                        let q = $div(pi, z);
                        $mul($mul($mul(q, q), x), y)
                    }
                    crate::batch::STRESS => {
                        let q = $div(pi, y);
                        $mul($mul(q, q), x)
                    }
                    _ => $mul(pi, $div($sqrt(x), $sqrt(y))),
                };
                // SAFETY: the chunk `o` holds `$w` values, the size of one vector.
                unsafe { $store(o.as_mut_ptr(), r) };
            }
        }
    };
}

kernel!(
    run_f64,
    neon_f64,
    f64,
    float64x2_t,
    2,
    vdupq_n_f64,
    vld1q_f64,
    vst1q_f64,
    vmulq_f64,
    vdivq_f64,
    vsqrtq_f64
);
kernel!(
    run_f32,
    neon_f32,
    f32,
    float32x4_t,
    4,
    vdupq_n_f32,
    vld1q_f32,
    vst1q_f32,
    vmulq_f32,
    vdivq_f32,
    vsqrtq_f32
);
