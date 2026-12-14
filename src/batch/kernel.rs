//! Scalar lane kernel: the lanes run in chunks of at most [`LANES`] on the stack.

use crate::error::Error;
use crate::float::Float;

/// The most lanes of one chunk.
pub(crate) const LANES: usize = 64;

/// Writes `f(k)` to `out[k]` for each lane. The caller has checked the lengths.
pub(crate) fn run<T: Float>(out: &mut [Result<T, Error>], f: impl Fn(usize) -> Result<T, Error>) {
    for (c, chunk) in out.chunks_mut(LANES).enumerate() {
        for (j, o) in chunk.iter_mut().enumerate() {
            *o = f(c * LANES + j);
        }
    }
}
