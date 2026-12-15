//! Scalar lane kernel: the lanes run in chunks of at most [`LANES`] on the stack.

use crate::error::Error;
use crate::float::Float;

/// The most lanes of one chunk.
pub(crate) const LANES: usize = 64;

/// Writes the results of the lanes to `out`. The caller has checked the lengths.
pub(crate) fn run<T: Float>(
    out: &mut [Result<T, Error>],
    mut lanes: impl Iterator<Item = Result<T, Error>>,
) {
    for chunk in out.chunks_mut(LANES) {
        for (o, r) in chunk.iter_mut().zip(lanes.by_ref()) {
            *o = r;
        }
    }
}
