//! Scalar lane kernels: the lanes run in chunks of at most [`LANES`] on the stack.

use crate::error::Error;
use crate::float::Float;

/// The most lanes of one chunk.
pub(crate) const LANES: usize = 64;

/// Runs `f` on each lane of two inputs. The caller has checked that the lengths are equal.
pub(crate) fn run2<T: Float>(
    a: &[T],
    b: &[T],
    out: &mut [Result<T, Error>],
    f: fn(T, T) -> Result<T, Error>,
) {
    for ((ca, cb), co) in a
        .chunks(LANES)
        .zip(b.chunks(LANES))
        .zip(out.chunks_mut(LANES))
    {
        for ((x, y), o) in ca.iter().zip(cb).zip(co) {
            *o = f(*x, *y);
        }
    }
}

/// Runs `f` on each lane of three inputs. The caller has checked that the lengths are equal.
pub(crate) fn run3<T: Float>(
    a: &[T],
    b: &[T],
    c: &[T],
    out: &mut [Result<T, Error>],
    f: fn(T, T, T) -> Result<T, Error>,
) {
    for (((ca, cb), cc), co) in a
        .chunks(LANES)
        .zip(b.chunks(LANES))
        .zip(c.chunks(LANES))
        .zip(out.chunks_mut(LANES))
    {
        for (((x, y), z), o) in ca.iter().zip(cb).zip(cc).zip(co) {
            *o = f(*x, *y, *z);
        }
    }
}
