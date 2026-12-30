//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_stability::*;
use std::panic::catch_unwind;

// not here: error_kind: C only, it turns an error code into a number for C callers
// not here: error_kind_name: C only, it gives a text
// not here: note_text: C only, it gives a text
// not here: version: C only, it gives a text (the Rust constant is VERSION)
// not here: batch_kernel: gives a text, no argument
// not here: batch_force_scalar: its argument is a switch, not a number

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

#[test]
fn euler_and_secant() {
    sweeps! {
        euler_load(e = 2.0e5, i = 1.0e6, l = 3000.0) => euler_load(e, i, l);
        euler_stress(e = 2.0e5, s = 100.0) => euler_stress(e, s);
        euler_slenderness(e = 2.0e5, s = 100.0) => euler_slenderness(e, s);
        euler_load_foundation(e = 2.0e5, i = 1.0e6, l = 3000.0, k = 1.0) => euler::euler_load_foundation(e, i, l, k);
        stepped_column_factor(e = 200.0, i1 = 3.0, l1 = 1.0, n1 = 1.0, i2 = 3.0, l2 = 2.0, n2 = 1.0)
            => euler::stepped_column_factor(e, i1, l1, n1, i2, l2, n2);
        secant_max_stress(s = 100.0, e = 2.0e5, l = 100.0, c = 0.25) => secant_max_stress(s, e, l, c);
        secant_yield_stress(y = 250.0, e = 2.0e5, l = 100.0, c = 0.25) => secant_yield_stress(y, e, l, c);
        secant_max_stress_unequal(s = 100.0, e = 2.0e5, l = 100.0, a = 0.1, b = 0.25)
            => secant::secant_max_stress_unequal(s, e, l, a, b);
        secant_yield_stress_unequal(y = 250.0, e = 2.0e5, l = 100.0, a = 0.1, b = 0.25)
            => secant::secant_yield_stress_unequal(y, e, l, a, b);
    }
}

#[test]
fn johnson_and_alignment() {
    sweeps! {
        johnson_transition(y = 250.0, e = 2.0e5) => johnson_transition(y, e);
        johnson_stress(y = 250.0, e = 2.0e5, l = 50.0) => johnson_stress(y, e, l);
        rankine_stress(y = 250.0, e = 2.0e5, l = 50.0) => rankine_stress(y, e, l);
        tangent_modulus(e = 2.0e5, s = 250.0, n = 10.0, x = 100.0) => johnson::tangent_modulus(e, s, n, x);
        tangent_modulus_stress(e = 2.0e5, s = 250.0, n = 10.0, l = 100.0) => johnson::tangent_modulus_stress(e, s, n, l);
        k_braced(a = 1.0, b = 1.0) => k_braced(a, b);
        k_sway(a = 1.0, b = 1.0) => k_sway(a, b);
        g_for_k_braced(k = 0.8, b = 1.0) => alignment::g_for_k_braced(k, b);
        g_for_k_sway(k = 1.5, b = 1.0) => alignment::g_for_k_sway(k, b);
        stability_functions(p = 1.0) => alignment::stability_functions(p);
    }
}

#[test]
fn torsional_and_ltb() {
    sweeps! {
        torsional_load(e = 2.0e5, g = 8.0e4, j = 1.0e6, cw = 1.0e10, l = 3000.0, r0 = 100.0)
            => torsional_load(e, g, j, cw, l, r0);
        flexural_torsional_symmetric(py = 3.0, pz = 1.0, h = 0.5) => flexural_torsional_symmetric(py, pz, h);
        flexural_torsional_load(px = 3.0, py = 1.0, pz = 2.0, x = 0.0, y = 0.0, r = 1.0)
            => flexural_torsional_load(px, py, pz, x, y, r);
        ltb_moment(e = 2.0e5, g = 8.0e4, iy = 1.0e6, j = 1.0e4, cw = 1.0e10, l = 3000.0, k = 1.0, kw = 1.0)
            => ltb_moment(e, g, iy, j, cw, l, k, kw);
        ltb_length(e = 2.0e11, g = 8.0e10, iy = 1.0e-6, j = 1.0e-8, cw = 1.0e-9, m = 1.0e4)
            => ltb_length(e, g, iy, j, cw, m);
        ltb_moment_monosymmetric(e = 2.0e11, g = 8.0e10, iy = 1.0e-6, j = 1.0e-8, cw = 1.0e-9, b = 0.0, l = 4.0)
            => ltb::ltb_moment_monosymmetric(e, g, iy, j, cw, b, l);
    }
}

#[test]
fn plate_and_beam_column() {
    sweeps! {
        plate_k_compression(a = 1.0) => plate_k_compression(a);
        plate_k_biaxial(a = 1.0, p = 0.5) => plate_k_biaxial(a, p);
        plate_critical_stress(k = 4.0, e = 2.0e5, nu = 0.3, t = 10.0, b = 200.0)
            => plate_critical_stress(k, e, nu, t, b);
        plate_k_compression_clamped(a = 1.0) => plate::plate_k_compression_clamped(a);
        plate_k_compression_free_edge(a = 1.0, nu = 0.3) => plate::plate_k_compression_free_edge(a, nu);
        amplification_uniform_load(p = 0.5) => amplification_uniform_load(p);
        amplification_point_load(p = 0.5) => amplification_point_load(p);
        amplification_end_moments(p = 0.5, b = 0.5) => amplification_end_moments(p, b);
        amplification_fixed_uniform_end(p = 0.5) => beamcolumn::amplification_fixed_uniform_end(p);
        amplification_fixed_uniform_mid(p = 0.5) => beamcolumn::amplification_fixed_uniform_mid(p);
        amplification_fixed_point_load(p = 0.5) => beamcolumn::amplification_fixed_point_load(p);
        deflection_amplification_uniform_load(p = 0.5) => beamcolumn::deflection_amplification_uniform_load(p);
        deflection_amplification_point_load(p = 0.5) => beamcolumn::deflection_amplification_point_load(p);
        deflection_amplification_fixed_uniform_load(p = 0.5)
            => beamcolumn::deflection_amplification_fixed_uniform_load(p);
        deflection_amplification_fixed_point_load(p = 0.5)
            => beamcolumn::deflection_amplification_fixed_point_load(p);
    }
}

/// Empty lists and lists of a wrong length: an error, never a panic.
#[test]
fn batch_lengths() {
    let a = [2.0e5_f64; 3];
    let mut out = [Ok(0.0); 3];
    let mut none: [Result<f64, Error>; 0] = [];
    for (name, n_in, n_out) in [
        ("empty input", 0, 3),
        ("short", 2, 3),
        ("long", 3, 2),
        ("empty out", 3, 0),
    ] {
        let input = a.get(..n_in).unwrap();
        let slot = out.get_mut(..n_out).unwrap();
        let r = catch_unwind(AssertUnwindSafe(|| euler_load_batch(input, &a, &a, slot)));
        let r = r.unwrap_or_else(|_| panic!("panic in euler_load_batch {name}"));
        assert_eq!(
            r.is_ok(),
            n_in == 3 && n_out == 3,
            "euler_load_batch {name}"
        );
    }
    assert!(
        euler_load_batch::<f64>(&[], &[], &[], &mut none).is_ok(),
        "empty lists are fine"
    );
    assert!(
        euler_stress_batch(&a, &a[..2], &mut out).is_err(),
        "euler_stress_batch"
    );
    assert!(
        euler_slenderness_batch(&a[..1], &a, &mut out).is_err(),
        "euler_slenderness_batch"
    );
}
