//! Slopes, bits, warnings and corners of the `_u` forms of the secant and alignment functions.

use ricemath_stability::alignment::{
    g_for_k_braced, g_for_k_braced_propagate, g_for_k_braced_u, g_for_k_sway,
    g_for_k_sway_propagate, k_braced, k_braced_propagate, k_braced_u, k_sway, k_sway_propagate,
    stability_functions, stability_functions_propagate, stability_functions_u,
};
use ricemath_stability::secant::{
    secant_max_stress, secant_max_stress_propagate, secant_max_stress_unequal,
    secant_max_stress_unequal_propagate, secant_max_stress_unequal_u, secant_yield_stress,
    secant_yield_stress_propagate, secant_yield_stress_unequal,
    secant_yield_stress_unequal_propagate, secant_yield_stress_unequal_u,
};
use ricemath_stability::uncertain::Measured;

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * (1.0 + b.abs())
}

/// Central difference slope of `f` in input `i`.
fn slope<const N: usize>(f: &dyn Fn([f64; N]) -> f64, x: [f64; N], i: usize) -> f64 {
    let h = 1e-6 * x[i].abs().max(1e-3);
    let (mut lo, mut hi) = (x, x);
    lo[i] -= h;
    hi[i] += h;
    (f(hi) - f(lo)) / (2.0 * h)
}

fn check<const N: usize>(f: &dyn Fn([f64; N]) -> f64, g: [f64; N], x: [f64; N]) {
    for (i, gi) in g.iter().enumerate() {
        let fd = slope(f, x, i);
        assert!(close(*gi, fd, 2e-5), "input {i}: {} against {fd}", gi);
    }
}

#[test]
fn slopes_match_central_differences() {
    let x = [120.0, 200_000.0, 60.0, 0.3];
    let r = secant_max_stress_propagate(x, [0.0; 4], None).unwrap();
    check(
        &|v| secant_max_stress(v[0], v[1], v[2], v[3]).unwrap(),
        r.gradient,
        x,
    );
    let x = [250.0, 200_000.0, 90.0, 0.3];
    let r = secant_yield_stress_propagate(x, [0.0; 4], None).unwrap();
    check(
        &|v| secant_yield_stress(v[0], v[1], v[2], v[3]).unwrap(),
        r.gradient,
        x,
    );
    for ends in [[0.1, 0.3], [0.2, 0.3], [-0.2, 0.3]] {
        let x = [150.0, 200_000.0, 80.0, ends[0], ends[1]];
        let r = secant_max_stress_unequal_propagate(x, [0.0; 5], None).unwrap();
        let f = |v: [f64; 5]| secant_max_stress_unequal(v[0], v[1], v[2], v[3], v[4]).unwrap();
        check(&f, r.gradient, x);
        let x = [250.0, 200_000.0, 90.0, ends[0], ends[1]];
        let r = secant_yield_stress_unequal_propagate(x, [0.0; 5], None).unwrap();
        let f = |v: [f64; 5]| secant_yield_stress_unequal(v[0], v[1], v[2], v[3], v[4]).unwrap();
        check(&f, r.gradient, x);
    }
    let x = [1.3, 2.1];
    let r = k_braced_propagate(x, [0.0; 2], None).unwrap();
    check(&|v| k_braced(v[0], v[1]).unwrap(), r.gradient, x);
    let r = k_sway_propagate(x, [0.0; 2], None).unwrap();
    check(&|v| k_sway(v[0], v[1]).unwrap(), r.gradient, x);
    let x = [0.8, 1.0];
    let r = g_for_k_braced_propagate(x, [0.0; 2], None).unwrap();
    check(&|v| g_for_k_braced(v[0], v[1]).unwrap(), r.gradient, x);
    let x = [1.5, 1.0];
    let r = g_for_k_sway_propagate(x, [0.0; 2], None).unwrap();
    check(&|v| g_for_k_sway(v[0], v[1]).unwrap(), r.gradient, x);
}

#[test]
fn stability_function_slopes_match_central_differences() {
    for p in [0.0005, 0.02, 0.09, 0.3, 0.405, 0.9, 2.0, 3.5] {
        let r = stability_functions_propagate([p], [0.0], None).unwrap();
        for (k, out) in r.iter().enumerate() {
            let f = |v: [f64; 1]| stability_functions(v[0]).unwrap()[k];
            let h = 1e-6;
            let fd = (f([p + h]) - f([(p - h).max(0.0)])) / (p + h - (p - h).max(0.0));
            assert!(close(out.gradient[0], fd, 2e-5), "p {p} output {k}");
            assert_eq!(
                out.output.value.to_bits(),
                stability_functions(p).unwrap()[k].to_bits()
            );
        }
    }
    let at_zero = stability_functions_propagate([0.0], [0.0], None).unwrap();
    assert!(close(
        at_zero[0].gradient[0],
        -2.0 * 9.869_604_401_089_358 / 15.0,
        1e-9
    ));
    assert!(close(
        at_zero[1].gradient[0],
        9.869_604_401_089_358 / 30.0,
        1e-9
    ));
}

#[test]
fn value_bits_and_zero_deviation() {
    let u = secant_max_stress_unequal_u(
        Measured::exact(150.0_f64),
        Measured::exact(200_000.0),
        Measured::exact(80.0),
        Measured::exact(0.1),
        Measured::exact(0.3),
    )
    .unwrap();
    let plain = secant_max_stress_unequal(150.0_f64, 200_000.0, 80.0, 0.1, 0.3).unwrap();
    assert_eq!(u.value.to_bits(), plain.to_bits());
    assert_eq!(u.std_dev, 0.0);
    let u = k_braced_u(Measured::exact(1.3_f32), Measured::exact(2.1)).unwrap();
    assert_eq!(u.value.to_bits(), k_braced(1.3_f32, 2.1).unwrap().to_bits());
    let u = stability_functions_u(Measured::exact(0.5_f64)).unwrap();
    assert_eq!(u.first.unwrap().std_dev, 0.0);
}

#[test]
fn near_limit_warns_and_stays_a_result() {
    let w = k_braced_u(Measured::new(0.5, 0.3).unwrap(), Measured::exact(2.0)).unwrap();
    assert_eq!(w.warning.unwrap().input, "ga");
    let w = g_for_k_braced_u(Measured::new(0.8, 0.11).unwrap(), Measured::exact(1.0)).unwrap();
    assert_eq!(w.warning.unwrap().input, "k");
    let w = stability_functions_u(Measured::new(0.05, 0.1).unwrap()).unwrap();
    assert_eq!(w.first.unwrap().warning.unwrap().input, "p");
    let w = secant_max_stress_unequal_u(
        Measured::exact(150.0),
        Measured::exact(200_000.0),
        Measured::exact(80.0),
        Measured::new(0.29, 0.01).unwrap(),
        Measured::exact(0.3),
    )
    .unwrap();
    assert_eq!(w.warning.unwrap().input, "ecc_a");
}

#[test]
fn yield_unequal_corner_uses_the_larger_side() {
    // With ecc_b = 0 the plain result is min(Euler stress, y). The Euler stress is
    // pi^2 e / slenderness^2 = 197.39 here, and y is just below it.
    let pi2 = core::f64::consts::PI * core::f64::consts::PI;
    let (e, l) = (200_000.0, 100.0);
    let y = pi2 * e / (l * l) - 1.0;
    let u = secant_yield_stress_unequal_u(
        Measured::new(y, 0.5).unwrap(),
        Measured::new(e, 2_000.0).unwrap(),
        Measured::exact(l),
        Measured::exact(0.0),
        Measured::exact(0.0),
    )
    .unwrap();
    assert!(u.warning.is_some());
    // Euler side: sd = pi^2 * 2000 / l^2 = 1.97; yield side: sd = 0.5.
    assert!(u.std_dev >= 1.9);
    let far = secant_yield_stress_unequal_u(
        Measured::new(y - 100.0, 0.5).unwrap(),
        Measured::new(e, 2_000.0).unwrap(),
        Measured::exact(l),
        Measured::exact(0.0),
        Measured::exact(0.0),
    )
    .unwrap();
    assert!(far.warning.is_none());
}
