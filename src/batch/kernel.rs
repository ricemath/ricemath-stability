//! Scalar lane kernel: the lanes run in chunks of at most [`LANES`] on the stack.

use crate::error::Error;
use crate::float::Float;

/// The most lanes of one chunk.
pub(crate) const LANES: usize = 64;

/// The operation of a SIMD kernel.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Op {
    /// `euler_load`: arguments `e`, `i`, `l_eff`.
    Load,
    /// `euler_stress`: arguments `e`, `slenderness`.
    Stress,
    /// `euler_slenderness`: arguments `e`, `stress`.
    Slenderness,
}

#[cfg(feature = "simd")]
/// The raw result of `op` for one lane, with the operations of the scalar function.
pub(crate) fn lane<T: Float>(op: Op, a: T, b: T, c: T) -> T {
    match op {
        Op::Load => {
            let q = T::PI / c;
            q * q * a * b
        }
        Op::Stress => {
            let q = T::PI / b;
            q * q * a
        }
        Op::Slenderness => T::PI * (a.sqrt() / b.sqrt()),
    }
}

/// Writes the results of the lanes to `out`, with the SIMD kernel when it is in use. The caller has
/// checked the lengths. `check` is the input check of the scalar
/// function, `scalar` is the scalar function. Unused arguments of `op` are copies of `b`.
pub(crate) fn run_op<T: Float>(
    op: Op,
    [a, b, c]: [&[T]; 3],
    out: &mut [Result<T, Error>],
    check: impl Fn(T, T, T) -> Result<(), Error>,
    scalar: impl Fn(T, T, T) -> Result<T, Error>,
) {
    let mut raw = [T::ZERO; LANES];
    let chunks = out
        .chunks_mut(LANES)
        .zip(a.chunks(LANES))
        .zip(b.chunks(LANES).zip(c.chunks(LANES)));
    for ((o, x), (y, z)) in chunks {
        let r = raw.split_at_mut(o.len()).0;
        if T::vector(op, x, y, z, r) {
            let lanes = x.iter().zip(y).zip(z).zip(r.iter());
            for (res, (((&p, &q), &s), &v)) in o.iter_mut().zip(lanes) {
                *res = check(p, q, s).and_then(|()| crate::error::finite(v));
            }
        } else {
            let lanes = x.iter().zip(y).zip(z);
            for (res, ((&p, &q), &s)) in o.iter_mut().zip(lanes) {
                *res = scalar(p, q, s);
            }
        }
    }
}
