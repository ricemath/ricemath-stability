//! Equation and register checks for the documented column and beam derivations.
mod common;

use ricemath_stability::beamcolumn::{
    amplification_end_moments, amplification_fixed_point_load, amplification_fixed_uniform_end,
    amplification_fixed_uniform_mid, amplification_point_load, amplification_uniform_load,
    deflection_amplification_fixed_point_load, deflection_amplification_fixed_uniform_load,
    deflection_amplification_point_load, deflection_amplification_uniform_load,
};
use ricemath_stability::euler::{euler_load_foundation, stepped_column_factor};
use ricemath_stability::secant::{secant_max_stress_unequal, secant_yield_stress_unequal};
use ricemath_stability::{
    Error, johnson_stress, johnson_transition, rankine_stress, secant_max_stress,
    secant_yield_stress,
};

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 2e-11 * expected.abs().max(1.0),
        "{actual} != {expected}"
    );
}

#[test]
fn named_functions_have_derived_rustdoc() {
    for (source, names) in [
        (
            include_str!("../src/beamcolumn.rs"),
            &[
                "amplification_uniform_load",
                "amplification_point_load",
                "amplification_end_moments",
                "amplification_fixed_uniform_mid",
                "amplification_fixed_uniform_end",
                "amplification_fixed_point_load",
                "deflection_amplification_uniform_load",
                "deflection_amplification_point_load",
                "deflection_amplification_fixed_uniform_load",
                "deflection_amplification_fixed_point_load",
            ][..],
        ),
        (
            include_str!("../src/secant.rs"),
            &[
                "secant_max_stress",
                "secant_yield_stress",
                "secant_max_stress_unequal",
                "secant_yield_stress_unequal",
            ][..],
        ),
        (
            include_str!("../src/johnson.rs"),
            &["johnson_stress", "johnson_transition", "rankine_stress"][..],
        ),
        (
            include_str!("../src/euler.rs"),
            &["euler_load_foundation", "stepped_column_factor"][..],
        ),
    ] {
        for name in names {
            let signature = format!("pub fn {name}<");
            let (before, _) = source
                .rsplit_once(&signature)
                .unwrap_or_else(|| panic!("signature missing: {name}"));
            let references = before
                .rsplit_once("/// # References")
                .unwrap_or_else(|| panic!("references missing: {name}"))
                .1;
            assert!(references.contains("Kind: derived."), "{name}");
            assert!(references.contains("Status: complete."), "{name}");
        }
    }
}

#[test]
fn pinned_moments_satisfy_slice_equilibrium() {
    // Given k = 1, L = 2u and q = 1, M'' + M = -1.
    let u = 0.8_f64;
    let p = (2.0 * u / core::f64::consts::PI).powi(2);
    let moment = |x: f64| x.cos() / u.cos() - 1.0;
    let dx = 1e-3;
    let x = 0.2;
    let curvature = (moment(x + dx) - 2.0 * moment(x) + moment(x - dx)) / dx.powi(2);
    assert!((curvature + moment(x) + 1.0).abs() < 2e-7);
    close(moment(u), 0.0);
    close(
        amplification_uniform_load(p).unwrap() * u * u / 2.0,
        moment(0.0),
    );
    // Q = 2: the support-to-centre moment has derivative Q/2 at the centre.
    let c = 1.0 / u.cos();
    close(c * u.cos(), 1.0);
    close(amplification_point_load(p).unwrap() * u, c * u.sin());
    for beta in [-1.0, -0.2, (2.0 * u).cos(), 0.7, 1.0] {
        let b = (1.0 - beta * (2.0 * u).cos()) / (2.0 * u).sin();
        let interior = beta > (2.0 * u).cos();
        let expected = if interior { beta.hypot(b) } else { 1.0 };
        close(amplification_end_moments(p, beta).unwrap(), expected);
    }
    let report = common::replay::<f64, _>("amplification_uniform_load", "-", |c| {
        Ok(vec![amplification_uniform_load(c.arg(0))?])
    });
    assert!(report.rows > 0);
}

#[test]
fn fixed_moments_satisfy_zero_rotation() {
    for u in [0.4_f64, 1.3, 2.8] {
        let p = (2.0 * u / core::f64::consts::PI).powi(2);
        // q = k = 1: integrate M = A cos x - 1 from the centre to the end.
        let a = u / u.sin();
        close(a * u.sin() - u, 0.0);
        close(
            amplification_fixed_uniform_mid(p).unwrap() * u * u / 6.0,
            a - 1.0,
        );
        close(
            amplification_fixed_uniform_end(p).unwrap() * (-u * u / 3.0),
            a * u.cos() - 1.0,
        );
        // Q = 2, k = 1: M = sin(x-u/2)/cos(u/2) on the half span.
        let h = u / 2.0;
        close((-h).cos() - h.cos(), 0.0);
        close(amplification_fixed_point_load(p).unwrap() * h, h.tan());
    }
}

#[test]
fn deflections_satisfy_moment_equilibrium_and_zero_load_limits() {
    for u in [0.4_f64, 1.3] {
        let p = (2.0 * u / core::f64::consts::PI).powi(2);
        // E I = k = P = q = 1; Q = 2 for point loads.
        close(
            deflection_amplification_uniform_load(p).unwrap() * 5.0 * u.powi(4) / 24.0,
            1.0 / u.cos() - 1.0 - u * u / 2.0,
        );
        close(
            deflection_amplification_point_load(p).unwrap() * u.powi(3) / 3.0,
            u.tan() - u,
        );
        close(
            deflection_amplification_fixed_uniform_load(p).unwrap() * u.powi(4) / 24.0,
            u * (u / 2.0).tan() - u * u / 2.0,
        );
        close(
            deflection_amplification_fixed_point_load(p).unwrap() * u.powi(3) / 12.0,
            2.0 * ((u / 2.0).tan() - u / 2.0),
        );
    }
    let functions: [fn(f64) -> Result<f64, Error>; 9] = [
        amplification_uniform_load,
        amplification_point_load,
        amplification_fixed_uniform_mid,
        amplification_fixed_uniform_end,
        amplification_fixed_point_load,
        deflection_amplification_uniform_load,
        deflection_amplification_point_load,
        deflection_amplification_fixed_uniform_load,
        deflection_amplification_fixed_point_load,
    ];
    for function in functions {
        close(function(0.0).unwrap(), 1.0);
        close(function(1e-12).unwrap(), 1.0);
    }
}

#[test]
fn secant_stresses_satisfy_eccentric_equilibrium_and_yield() {
    let e = 200_000.0;
    let slenderness = 100.0;
    let ecc = 0.3;
    let sigma = 80.0;
    let u = slenderness * 0.5 * f64::sqrt(sigma / e);
    close(
        secant_max_stress(sigma, e, slenderness, ecc).unwrap(),
        sigma + sigma * ecc / u.cos(),
    );
    let sy = 250.0;
    let s = secant_yield_stress(sy, e, slenderness, ecc).unwrap();
    let angle = slenderness * 0.5 * f64::sqrt(s / e);
    close((s - sy) * angle.cos() + s * ecc, 0.0);
    for beta in [-1.0, 0.5, 1.0] {
        let s = secant_yield_stress_unequal(sy, e, slenderness, beta * ecc, ecc).unwrap();
        let angle = slenderness * 0.5 * f64::sqrt(s / e);
        let amp = if beta > (2.0 * angle).cos() {
            f64::sqrt(1.0 + beta * beta - 2.0 * beta * (2.0 * angle).cos()) / (2.0 * angle).sin()
        } else {
            1.0
        };
        close(s * (1.0 + ecc * amp), sy);
        close(
            secant_max_stress_unequal(s, e, slenderness, beta * ecc, ecc).unwrap(),
            sy,
        );
    }
    close(secant_max_stress(0.0, e, slenderness, 0.0).unwrap(), 0.0);
    close(
        secant_yield_stress_unequal(sy, e, slenderness, 0.0, 0.0).unwrap(),
        sy.min(core::f64::consts::PI.powi(2) * e / slenderness.powi(2)),
    );
}

#[test]
fn johnson_tangency_and_rankine_reciprocals() {
    let e = 200_000.0;
    let sy = 250.0;
    let lt = johnson_transition(sy, e).unwrap();
    let c = sy * sy / (4.0 * core::f64::consts::PI.powi(2) * e);
    close(sy - c * lt * lt, sy / 2.0);
    close(
        -2.0 * c * lt,
        -2.0 * core::f64::consts::PI.powi(2) * e / lt.powi(3),
    );
    for lambda in [0.0, lt / 2.0, lt, 2.0 * lt] {
        let expected = if lambda <= lt {
            sy - c * lambda * lambda
        } else {
            core::f64::consts::PI.powi(2) * e / lambda.powi(2)
        };
        close(johnson_stress(sy, e, lambda).unwrap(), expected);
        let s = rankine_stress(sy, e, lambda).unwrap();
        close(
            1.0 / s,
            1.0 / sy + lambda * lambda / (core::f64::consts::PI.powi(2) * e),
        );
    }
}

#[test]
fn foundation_modes_satisfy_differential_equation_and_integer_minimum() {
    let e = 200.0;
    let i = 3.0;
    let l = 4.0;
    for k_f in [0.0, 100.0, 10_000.0] {
        let [p, m] = euler_load_foundation(e, i, l, k_f).unwrap();
        let k = m * core::f64::consts::PI / l;
        close(e * i * k.powi(4) - p * k * k + k_f, 0.0);
        for candidate in 1..=12 {
            let q = f64::from(candidate) * core::f64::consts::PI / l;
            assert!(p <= e * i * q * q + k_f / (q * q) + 1e-10);
        }
    }
}

#[test]
fn stepped_column_matches_segment_slopes_and_uniform_limit() {
    let (e, i1, l1, n1, i2, l2, n2) = (200.0, 3.0, 1.2, 2.0, 1.0, 0.8, 0.7);
    let factor = stepped_column_factor(e, i1, l1, n1, i2, l2, n2).unwrap();
    let k1 = f64::sqrt(factor * n1 / (e * i1));
    let k2 = f64::sqrt(factor * n2 / (e * i2));
    let slope = k2 * (k2 * l2).cos();
    let zs = n2 / n1 * (k2 * l2).sin();
    close(-zs * k1 * (k1 * l1).sin() + slope * (k1 * l1).cos(), 0.0);
    close(
        stepped_column_factor(e, i1, l1, n1, i1, l2, n1).unwrap(),
        core::f64::consts::PI.powi(2) * e * i1 / (4.0 * (l1 + l2).powi(2) * n1),
    );
}
