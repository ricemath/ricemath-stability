//! Boundary checks for the clamped and free-edge plate searches (mutation row 4).
mod common;

use ricemath_stability::Error;
use ricemath_stability::plate::{
    plate_k_compression, plate_k_compression_clamped, plate_k_compression_free_edge,
};

#[test]
fn free_edge_without_a_positive_start_has_no_supported_root() {
    // Given nu = 1/2 and a short plate, the residual is negative at the first sample and
    // keeps its sign, when the search runs, then it reports InvalidInput "alpha".
    for (alpha, alpha32) in [0.05_f64, 0.1, 0.2, 0.3, 0.4, 0.5]
        .into_iter()
        .zip([0.05_f32, 0.1, 0.2, 0.3, 0.4, 0.5])
    {
        let r64 = plate_k_compression_free_edge(alpha, 0.5);
        assert!(
            matches!(r64, Err(Error::InvalidInput { name: "alpha", .. })),
            "alpha {alpha}: {r64:?}"
        );
        let r32 = plate_k_compression_free_edge(alpha32, 0.5);
        assert!(
            matches!(r32, Err(Error::InvalidInput { name: "alpha", .. })),
            "alpha {alpha}: {r32:?}"
        );
    }
}

#[test]
fn free_edge_roots_lie_in_the_search_interval_and_fall_with_alpha() {
    // Given a positive start residual, when the root is found, then it lies in
    // (1/alpha^2, (alpha + 1/alpha)^2] and k falls as alpha grows.
    for nu in [0.0_f64, 0.25, 0.5] {
        let mut previous = f64::INFINITY;
        for i in 4..=40_u32 {
            let alpha = f64::from(i) * 0.25;
            let k = plate_k_compression_free_edge(alpha, nu).unwrap();
            let lo = 1.0 / (alpha * alpha);
            let hi = (alpha + 1.0 / alpha) * (alpha + 1.0 / alpha);
            assert!(k > lo && k <= hi, "alpha {alpha} nu {nu}: {k}");
            assert!(k < previous, "alpha {alpha} nu {nu}: {k} >= {previous}");
            previous = k;
        }
    }
    let report = common::replay::<f64, _>("plate_k_compression", "-", |c| {
        Ok(plate_k_compression(c.arg(0))?.to_vec())
    });
    assert!(report.rows > 0);
}

#[test]
fn clamped_narrowing_at_width_256_keeps_the_least_mode() {
    // Given alpha near 1075, where the mode interval is 256 wide, when the coefficient is
    // found, then mode m gives k_1(alpha/m) and its neighbours m - 1 and m + 1 give no less.
    for i in 0..12_u32 {
        let alpha = 1070.0_f64 + f64::from(i);
        let [k, m] = plate_k_compression_clamped(alpha).unwrap();
        assert!(m >= (alpha / 0.7).floor() && m <= (alpha / 0.6).floor() + 1.0);
        let tol = 1e-9 * k;
        let [k1, m1] = plate_k_compression_clamped(alpha / m).unwrap();
        assert_eq!(m1.to_bits(), 1.0_f64.to_bits());
        assert!((k1 - k).abs() <= tol, "alpha {alpha}: {k1} vs {k}");
        for n in [m - 1.0, m + 1.0] {
            let [kn, mn] = plate_k_compression_clamped(alpha / n).unwrap();
            assert_eq!(mn.to_bits(), 1.0_f64.to_bits());
            assert!(kn >= k - tol, "alpha {alpha} mode {n}: {kn} < {k}");
        }
    }
}

#[test]
fn clamped_single_candidate_returns_its_first_mode() {
    // Given alpha with only modes 1 and 2 as candidates, when the scan starts after lo,
    // then the result is a mode of the interval and is not larger than the other mode.
    for alpha in [0.3_f64, 0.5, 0.66, 0.9, 1.0, 1.2] {
        let [k, m] = plate_k_compression_clamped(alpha).unwrap();
        assert!(
            m.to_bits() == 1.0_f64.to_bits() || m.to_bits() == 2.0_f64.to_bits(),
            "alpha {alpha}: m {m}"
        );
        let [k_other, _] = plate_k_compression_clamped(alpha / (3.0 - m)).unwrap();
        assert!(
            k <= k_other * (1.0 + 1e-9),
            "alpha {alpha}: {k} > {k_other}"
        );
    }
}
