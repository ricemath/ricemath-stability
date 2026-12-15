//! AVX2 kernels: 4 lanes of `f64` or 8 lanes of `f32`. Each lane does the operations of the
//! scalar code in the same order: no fused multiply-add, no reordered product. The lanes that
//! do not fill a vector go to the scalar code.
//! This is the only module with unsafe code (intrinsics and calls of `target_feature`
//! functions). The module exists only with the feature `simd`, which is off by default.

use core::arch::x86_64::{
    __m256, __m256d, _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd, _mm256_loadu_ps, _mm256_mul_pd,
    _mm256_mul_ps, _mm256_set1_pd, _mm256_set1_ps, _mm256_sqrt_pd, _mm256_sqrt_ps,
    _mm256_storeu_pd, _mm256_storeu_ps,
};

use crate::batch::{Op, lane};
use crate::float::Float;

/// Tells if the processor has AVX2 (run-time check with `std`, compile-time check without).
pub(super) fn available() -> bool {
    #[cfg(feature = "std")]
    {
        std::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(feature = "std"))]
    {
        cfg!(target_feature = "avx2")
    }
}

macro_rules! kernel {
    ($run:ident, $avx:ident, $t:ty, $v:ty, $w:expr, $set1:ident, $load:ident, $store:ident,
     $mul:ident, $div:ident, $sqrt:ident) => {
        /// The lanes of `out`; `available()` is true.
        pub(super) fn $run(op: Op, a: &[$t], b: &[$t], c: &[$t], out: &mut [$t]) {
            let n = out.len() - out.len() % $w;
            let (oh, ot) = out.split_at_mut(n);
            let (ah, at) = a.split_at(n.min(a.len()));
            let (bh, bt) = b.split_at(n.min(b.len()));
            let (ch, ct) = c.split_at(n.min(c.len()));
            // SAFETY: `available()` is true, so the processor has AVX2.
            unsafe { $avx(op, ah, bh, ch, oh) };
            let tails = at.iter().zip(bt).zip(ct);
            for (o, ((&x, &y), &z)) in ot.iter_mut().zip(tails) {
                *o = lane(op, x, y, z);
            }
        }

        #[target_feature(enable = "avx2")]
        unsafe fn $avx(op: Op, a: &[$t], b: &[$t], c: &[$t], out: &mut [$t]) {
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
    avx_f64,
    f64,
    __m256d,
    4,
    _mm256_set1_pd,
    _mm256_loadu_pd,
    _mm256_storeu_pd,
    _mm256_mul_pd,
    _mm256_div_pd,
    _mm256_sqrt_pd
);
kernel!(
    run_f32,
    avx_f32,
    f32,
    __m256,
    8,
    _mm256_set1_ps,
    _mm256_loadu_ps,
    _mm256_storeu_ps,
    _mm256_mul_ps,
    _mm256_div_ps,
    _mm256_sqrt_ps
);
