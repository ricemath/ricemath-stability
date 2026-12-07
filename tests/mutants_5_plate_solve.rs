//! Boundary checks for the free-edge sample scan of the plate searches (mutation row 5).
mod common;

use ricemath_stability::Error;
use ricemath_stability::plate::{plate_k_compression, plate_k_compression_free_edge};

#[test]
fn free_edge_very_short_plate_has_no_root_in_the_interval() {
    // Given alpha = 0.001 with nu = 0.3 or 0.5, the residual keeps its sign on the 64 samples
    // of (1/alpha^2, (alpha + 1/alpha)^2], when the search runs, then it reports
    // InvalidInput "alpha" and gives no k above the interval end (a scan that takes the
    // interval end as its second sample walks past it and returns a root above it).
    let alpha = 0.001_f64;
    let hi = (alpha + 1.0 / alpha) * (alpha + 1.0 / alpha);
    for nu in [0.3_f64, 0.5] {
        let r = plate_k_compression_free_edge(alpha, nu);
        if let Ok(k) = r {
            assert!(k <= hi, "nu {nu}: k {k} above {hi}");
        }
        assert!(
            matches!(r, Err(Error::InvalidInput { name: "alpha", .. })),
            "nu {nu}: {r:?}"
        );
    }
}

#[test]
fn simply_supported_rows_still_replay() {
    // Given the generated rows of the simply supported plate, when they replay, then rows run.
    let report = common::replay::<f64, _>("plate_k_compression", "-", |c| {
        Ok(plate_k_compression(c.arg(0))?.to_vec())
    });
    assert!(report.rows > 0);
}
