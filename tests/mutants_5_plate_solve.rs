//! Boundary checks for the clamped mode search and the free-edge sample scan (mutation row 5).
mod common;

use ricemath_stability::Error;
use ricemath_stability::plate::{plate_k_compression_clamped, plate_k_compression_free_edge};

#[test]
fn clamped_f32_long_plate_keeps_the_least_mode_of_the_scan_window() {
    // Given an f32 plate so long that k of neighbouring modes differs only in the last bits,
    // when the mode search ends with a scan of at most 256 modes, then no mode within 128 of
    // the returned mode gives a smaller k_1(alpha/n) (one more halving loses this mode).
    let alpha = 138_217.11_f32;
    let [k, m] = plate_k_compression_clamped(alpha).unwrap();
    assert!(m >= (alpha / 0.7).floor() && m <= (alpha / 0.6).floor() + 1.0);
    for i in 0..=128_u16 {
        let n = m - 128.0 + f32::from(i);
        let [kn, mn] = plate_k_compression_clamped(alpha / n).unwrap();
        assert_eq!(mn.to_bits(), 1.0_f32.to_bits(), "mode {n}");
        assert!(kn >= k, "mode {n}: {kn} < {k} (mode {m})");
    }
}

#[test]
fn free_edge_very_short_plate_has_no_root_in_the_interval() {
    // Given alpha = 0.001 with nu = 0.3 or 0.5, the residual keeps its sign on the 64 samples
    // of (1/alpha^2, (alpha + 1/alpha)^2], when the search runs, then it reports
    // InvalidInput "alpha" and gives no k above the interval end.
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
