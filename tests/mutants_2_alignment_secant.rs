//! Tests that kill mutants of the alignment, secant, beam-column, Johnson and LTB rows.
//! Each test names the boundary or the bits that a changed operator would break.

use core::f64::consts::FRAC_PI_2;
use ricemath_stability::Error;
use ricemath_stability::alignment::{g_for_k_braced, g_for_k_sway};
use ricemath_stability::beamcolumn::deflection_amplification_uniform_load;
use ricemath_stability::ltb::ltb_moment_monosymmetric;
use ricemath_stability::secant::{
    secant_max_stress, secant_max_stress_unequal, secant_yield_stress_unequal,
};

const BRACED_K: Error = Error::InvalidInput {
    name: "k",
    reason: "must be finite and in (1/2, 1)",
};
const SWAY_K: Error = Error::InvalidInput {
    name: "k",
    reason: "must be finite and greater than 1",
};

#[test]
fn braced_k_range_is_open_and_exact() {
    // Given a k outside (1/2, 1) or on its limit, when the inverse runs, then the range error.
    for k in [
        0.3_f64,
        0.5,
        1.0,
        1.5,
        0.0,
        -1.0,
        f64::NEG_INFINITY,
        f64::INFINITY,
    ] {
        assert_eq!(g_for_k_braced(k, 5.0), Err(BRACED_K), "k = {k}");
    }
    assert_eq!(g_for_k_braced(f64::NAN, 5.0), Err(BRACED_K));
    assert!(g_for_k_braced(0.8_f64, 5.0).is_ok());
}

#[test]
fn sway_k_range_is_open_and_exact() {
    // Given k = 1 (the limit) or an infinite k, then the range error, not a later error.
    for k in [1.0_f64, 0.5, 0.0, -2.0, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(g_for_k_sway(k, 5.0), Err(SWAY_K), "k = {k}");
    }
    assert_eq!(g_for_k_sway(f64::NAN, 5.0), Err(SWAY_K));
    assert!(g_for_k_sway(2.0_f64, 5.0).is_ok());
}

#[test]
fn secant_max_stress_at_euler_stress_is_an_error() {
    // Given u exactly pi/2 (slenderness 2, e 1, sigma (pi/2)^2), cos(u) is still above 0
    // in floats, so only the comparison of u with pi/2 gives the error.
    let sigma = FRAC_PI_2 * FRAC_PI_2;
    let r = secant_max_stress(sigma, 1.0_f64, 2.0, 0.1);
    assert!(
        matches!(r, Err(Error::InvalidInput { name: "sigma", .. })),
        "{r:?}"
    );
}

#[test]
fn unequal_equal_beta_point_gives_double_stress_bits() {
    // Given beta equal to cos^2 u - sin^2 u, the amplification is exactly 1, so the stress is
    // sigma (1 + ecc_b) with ecc_b = 1: twice sigma, to the bit.
    for i in 1..240_u32 {
        let sigma = f64::from(i) * 0.01;
        let u = sigma.sqrt();
        let (sn, c) = (u.sin(), u.cos());
        let beta = c * c - sn * sn;
        let s = secant_max_stress_unequal(sigma, 1.0_f64, 2.0, beta, 1.0).unwrap();
        assert_eq!(s.to_bits(), (sigma * 2.0).to_bits(), "sigma = {sigma}");
    }
}

#[test]
fn unequal_opposite_ends_use_the_closed_form_bits() {
    // Given ecc_a = -ecc_b > 0, the answer is yield / (1 + ecc_b), to the bit (no root search).
    for i in 1..60_u32 {
        let b = f64::from(i) * 0.0173;
        let s = secant_yield_stress_unequal(250.0_f64, 200_000.0, 80.0, -b, b).unwrap();
        assert_eq!(s.to_bits(), (250.0 / (1.0 + b)).to_bits(), "b = {b}");
    }
}

#[test]
fn uniform_deflection_series_matches_exact_value() {
    // Given u = 0.9 (series branch), the amplification is 24 (sec u - 1 - u^2/2) / (5 u^4).
    let u = 0.9_f64;
    let p = (u / FRAC_PI_2) * (u / FRAC_PI_2);
    let z = u * u;
    let exact = 24.0 * (1.0 / u.cos() - 1.0 - z / 2.0) / (5.0 * z * z);
    let got = deflection_amplification_uniform_load(p).unwrap();
    assert!((got - exact).abs() <= 1e-12 * exact, "{got} {exact}");
}

#[test]
fn monosymmetric_zero_beta_gives_the_square_root_form_bits() {
    // Given beta_x = 0, the moment is py sqrt(cw/iy + g j / py); no division branch is used.
    let (e, g, iy, cw) = (2e5_f64, 8e4_f64, 1e6_f64, 1e10_f64);
    for i in 0..400_u32 {
        let l = 1000.0 + f64::from(i) * 7.3;
        let j = 1e4 + f64::from(i) * 13.0;
        let q = core::f64::consts::PI / l;
        let py = q * q * e * iy;
        let want = py * (cw / iy + g * j / py).sqrt();
        let got = ltb_moment_monosymmetric(e, g, iy, j, cw, 0.0, l).unwrap();
        assert_eq!(got.to_bits(), want.to_bits(), "l = {l}");
    }
}
