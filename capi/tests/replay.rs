//! Replay every fixture row through the C ABI and compare it with the Rust core.
#![cfg(test)]

use core::ptr::null_mut;
use ricemath_stability::{self as r, Error, Float};
use ricemath_stability_capi::{self as c, RmStabilityErrorDetail, error_code, fault_of};
use std::collections::BTreeSet;
use std::time::Instant;

fn detail(dirty: bool) -> RmStabilityErrorDetail {
    RmStabilityErrorDetail {
        code: if dirty { -1 } else { 0 },
        set: if dirty { 31 } else { 0 },
        expected: u64::from(dirty),
        found: u64::from(dirty),
        index: u64::from(dirty),
        expected_value: f64::from(u8::from(dirty)),
        found_value: f64::from(u8::from(dirty)),
        field: [core::ffi::c_char::from(dirty); 32],
        reason: [core::ffi::c_char::from(dirty); 128],
    }
}

fn detail_matches(got: &RmStabilityErrorDetail, error: Option<&Error>, names: &[&str]) -> bool {
    let want = error.map_or_else(|| detail(false), |e| fault_of(e, names).detail());
    got == &want
        && got.expected_value.to_bits() == want.expected_value.to_bits()
        && got.found_value.to_bits() == want.found_value.to_bits()
}

struct Check {
    valid: bool,
    code: i32,
    error: Option<Error>,
    names: &'static [&'static str],
    components: usize,
}

macro_rules! table {
    ($(($core:path, $c64:ident, $c32:ident, $count:literal, [$($arg:ident),+], [$($out:ident),+]);)+) => {
        const PLAN: &[&str] = &[$(stringify!($c64)),+];
        table!(@null null_f64, f64, 0x7ff8_dead_beef_0001;
            $(($c64, $count, [$($arg),+], [$($out),+]));+);
        table!(@null null_f32, f32, 0x7fc0_dead;
            $(($c32, $count, [$($arg),+], [$($out),+]));+);
        table!(@dispatch replay_f64, f64, 0x7ff8_dead_beef_0001;
            $(($core, $c64, $count, [$($arg),+], [$($out),+]));+);
        table!(@dispatch replay_f32, f32, 0x7fc0_dead;
            $(($core, $c32, $count, [$($arg),+], [$($out),+]));+);
    };
    (@values $v:ident; out) => { [$v] };
    (@values $v:ident; out_k, out_m) => { $v };
    (@pointer $p:ident, $out:ident) => {{
        let _ = stringify!($out);
        $p.next().unwrap()
    }};
    (@null $dispatch:ident, $t:ty, $bits:literal;
        $(($c:ident, $count:literal, [$($arg:ident),+], [$($out:ident),+]));+) => {
        fn $dispatch(name: &str, args: &[f64]) -> Option<usize> {
            $(if name == stringify!($c).trim_start_matches("rm_stability_").trim_end_matches("_f32") {
                let mut args = args.iter().copied();
                $(let $arg = <$t as Float>::from_f64(args.next().unwrap());)+
                let outputs = [$(stringify!($out)),+];
                for (j, field) in outputs.iter().enumerate() {
                    let marker = <$t>::from_bits($bits);
                    $(let mut $out = marker;)+
                    let mut pointers = [$(&raw mut $out),+];
                    pointers[j] = null_mut();
                    let mut pointers = pointers.into_iter();
                    let mut d = detail(true);
                    // SAFETY: each output is null or a separate writable local, as is detail.
                    let code = unsafe {
                        c::$c($($arg,)+ $(table!(@pointer pointers, $out),)+ &raw mut d)
                    };
                    let want = 4 + 256 * i32::try_from($count + j + 1).unwrap();
                    assert_eq!(code, want, "{name}: null {field}");
                    assert!([$($out),+].iter().all(|v| v.to_bits() == marker.to_bits()));
                    let mut expected = detail(false);
                    expected.code = want;
                    for (dst, src) in expected.field.iter_mut().zip(field.bytes()) {
                        *dst = core::ffi::c_char::from_ne_bytes([src]);
                    }
                    for (dst, src) in expected.reason.iter_mut().zip(b"the pointer is null") {
                        *dst = core::ffi::c_char::from_ne_bytes([*src]);
                    }
                    assert_eq!(d, expected, "{name}: null {field} detail");
                }
                return Some(outputs.len());
            })+
            None
        }
    };
    (@dispatch $dispatch:ident, $t:ty, $bits:literal;
        $(($core:path, $c:ident, $count:literal, [$($arg:ident),+], [$($out:ident),+]));+) => {
        fn $dispatch(name: &str, args: &[f64]) -> Option<Check> {
            $(if name == stringify!($c).trim_start_matches("rm_stability_").trim_end_matches("_f32") {
                assert_eq!(args.len(), $count, "{name}: argument count");
                let mut args = args.iter().copied();
                $(let $arg = <$t as Float>::from_f64(args.next().unwrap());)+
                let core = $core($($arg),+).map(|v| table!(@values v; $($out),+));
                let names: &'static [&'static str] = &[$(stringify!($arg),)+ $(stringify!($out)),+];
                let marker = <$t>::from_bits($bits);
                $(let mut $out = marker;)+
                let mut d = detail(true);
                // SAFETY: outputs and detail are separate, aligned, writable local values.
                let code = unsafe { c::$c($($arg,)+ $(&raw mut $out,)+ &raw mut d) };
                let outputs = [$($out),+];
                let valid = match &core {
                    Ok(want) => code == 0 && outputs.iter().zip(want)
                        .all(|(got, want)| got.to_bits() == want.to_bits()),
                    Err(e) => {
                        $($out = marker;)+
                        // SAFETY: outputs are separate writable locals; null detail is permitted.
                        let again = unsafe { c::$c($($arg,)+ $(&raw mut $out,)+ null_mut()) };
                        code == error_code(e, names) && again == code
                            && outputs.iter().chain([$($out),+].iter())
                                .all(|v| v.to_bits() == marker.to_bits())
                    }
                } && detail_matches(&d, core.as_ref().err(), names);
                return Some(Check { valid, code, error: core.err(), names, components: outputs.len() });
            })+
            None
        }
    };
}

table! {
    (r::euler::euler_load, rm_stability_euler_load, rm_stability_euler_load_f32, 3, [e, i, l_eff], [out]);
    (r::euler::euler_stress, rm_stability_euler_stress, rm_stability_euler_stress_f32, 2, [e, slenderness], [out]);
    (r::euler::euler_slenderness, rm_stability_euler_slenderness, rm_stability_euler_slenderness_f32, 2, [e, stress], [out]);
    (r::secant::secant_max_stress, rm_stability_secant_max_stress, rm_stability_secant_max_stress_f32, 4, [sigma, e, slenderness, ecc], [out]);
    (r::secant::secant_yield_stress, rm_stability_secant_yield_stress, rm_stability_secant_yield_stress_f32, 4, [yield_stress, e, slenderness, ecc], [out]);
    (r::johnson::johnson_transition, rm_stability_johnson_transition, rm_stability_johnson_transition_f32, 2, [yield_stress, e], [out]);
    (r::johnson::johnson_stress, rm_stability_johnson_stress, rm_stability_johnson_stress_f32, 3, [yield_stress, e, slenderness], [out]);
    (r::johnson::rankine_stress, rm_stability_rankine_stress, rm_stability_rankine_stress_f32, 3, [yield_stress, e, slenderness], [out]);
    (r::alignment::k_braced, rm_stability_k_braced, rm_stability_k_braced_f32, 2, [ga, gb], [out]);
    (r::alignment::k_sway, rm_stability_k_sway, rm_stability_k_sway_f32, 2, [ga, gb], [out]);
    (r::torsional::torsional_load, rm_stability_torsional_load, rm_stability_torsional_load_f32, 6, [e, g, j, cw, l_z, r0], [out]);
    (r::torsional::flexural_torsional_symmetric, rm_stability_flexural_torsional_symmetric, rm_stability_flexural_torsional_symmetric_f32, 3, [py, pz, h], [out]);
    (r::torsional::flexural_torsional_load, rm_stability_flexural_torsional_load, rm_stability_flexural_torsional_load_f32, 6, [px, py, pz, x0, y0, r0], [out]);
    (r::ltb::ltb_moment, rm_stability_ltb_moment, rm_stability_ltb_moment_f32, 8, [e, g, iy, j, cw, l, k, kw], [out]);
    (r::ltb::ltb_length, rm_stability_ltb_length, rm_stability_ltb_length_f32, 6, [e, g, iy, j, cw, m], [out]);
    (r::plate::plate_k_compression, rm_stability_plate_k_compression, rm_stability_plate_k_compression_f32, 1, [alpha], [out_k, out_m]);
    (r::plate::plate_k_biaxial, rm_stability_plate_k_biaxial, rm_stability_plate_k_biaxial_f32, 2, [alpha, phi], [out_k, out_m]);
    (r::plate::plate_critical_stress, rm_stability_plate_critical_stress, rm_stability_plate_critical_stress_f32, 5, [k, e, nu, t, b], [out]);
    (r::beamcolumn::amplification_uniform_load, rm_stability_amplification_uniform_load, rm_stability_amplification_uniform_load_f32, 1, [p], [out]);
    (r::beamcolumn::amplification_point_load, rm_stability_amplification_point_load, rm_stability_amplification_point_load_f32, 1, [p], [out]);
    (r::beamcolumn::amplification_end_moments, rm_stability_amplification_end_moments, rm_stability_amplification_end_moments_f32, 2, [p, beta], [out]);
}

fn fixture_matches(check: &Check, error: &str) -> bool {
    if let Some(name) = error.strip_prefix("InvalidInput:") {
        let position = check.names.iter().position(|n| *n == name).unwrap();
        check.code == 1 + 256 * i32::try_from(position + 1).unwrap()
            && matches!(&check.error, Some(Error::InvalidInput { name: got, .. }) if *got == name)
    } else if error == "NotFinite" {
        check.code == 2 && matches!(check.error, Some(Error::NotFinite))
    } else {
        error == "-" && check.error.is_none() && check.code == 0
    }
}

type Dispatch = fn(&str, &[f64]) -> Option<Check>;

fn replay(file: &str, text: &str, dispatch: Dispatch, counts: (usize, usize, usize)) {
    let start = Instant::now();
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
    let [function, case, args, index, error] = ["function", "case", "args", "index", "error"]
        .map(|name| columns.iter().position(|c| *c == name).unwrap());
    let mut seen = BTreeSet::new();
    let mut differences = Vec::new();
    let (mut rows, mut invalid, mut not_finite) = (0, 0, 0);
    for line in lines {
        let fields: Vec<_> = line.split('\t').collect();
        let name = fields[function];
        let values: Vec<f64> = fields[args]
            .split(',')
            .map(|s| s.parse().unwrap())
            .collect();
        let component: usize = fields[index].parse().unwrap();
        let check = dispatch(name, &values);
        if let Some(check) = &check {
            invalid += usize::from(matches!(check.error, Some(Error::InvalidInput { .. })));
            not_finite += usize::from(matches!(check.error, Some(Error::NotFinite)));
        }
        if !check.as_ref().is_some_and(|c| {
            c.valid && component < c.components && fixture_matches(c, fields[error])
        }) {
            differences.push(format!("{file}: {name} {} index {component}", fields[case]));
        }
        seen.insert(name);
        rows += 1;
    }
    println!(
        "{file}: {rows} rows, {invalid} InvalidInput, {not_finite} NotFinite, {:.6} seconds",
        start.elapsed().as_secs_f64()
    );
    assert!(
        differences.is_empty(),
        "{} differing rows (first 20):\n{}",
        differences.len(),
        differences
            .iter()
            .take(20)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
    assert_eq!((rows, invalid, not_finite), counts, "{file}: counts");
    assert_eq!(seen.len(), PLAN.len(), "{file}: function count");
    for name in PLAN {
        assert!(
            seen.contains(name.trim_start_matches("rm_stability_")),
            "{file}: missing {name}"
        );
    }
}

#[test]
fn replay_cases_f64() {
    replay(
        "cases.tsv",
        include_str!("../../tests/fixtures/cases.tsv"),
        replay_f64,
        (656, 72, 0),
    );
}

#[test]
fn replay_cases_f32() {
    replay(
        "cases_f32.tsv",
        include_str!("../../tests/fixtures/cases_f32.tsv"),
        replay_f32,
        (655, 72, 4),
    );
}

#[test]
fn input_checks() {
    let start = Instant::now();
    type InputRun = (
        &'static str,
        &'static str,
        Dispatch,
        fn(&str, &[f64]) -> Option<usize>,
    );
    let runs: [InputRun; 2] = [
        (
            "f64",
            include_str!("../../tests/fixtures/cases.tsv"),
            replay_f64,
            null_f64,
        ),
        (
            "f32",
            include_str!("../../tests/fixtures/cases_f32.tsv"),
            replay_f32,
            null_f32,
        ),
    ];
    for (file, text, dispatch, nulls) in runs {
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
        let [function, args, error] = ["function", "args", "error"]
            .map(|name| columns.iter().position(|c| *c == name).unwrap());
        let mut seen = BTreeSet::new();
        let (mut invalid, mut named, mut null) = (0, 0, 0);
        for line in lines {
            let fields: Vec<_> = line.split('\t').collect();
            if fields[error] != "-" || !seen.insert(fields[function]) {
                continue;
            }
            let name = fields[function];
            let values: Vec<f64> = fields[args]
                .split(',')
                .map(|v| v.parse().unwrap())
                .collect();
            assert!(
                dispatch(name, &values).unwrap().valid,
                "{file}: {name}: valid inputs"
            );
            for k in 0..values.len() {
                for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                    let mut changed = values.clone();
                    changed[k] = bad;
                    let check = dispatch(name, &changed).unwrap();
                    assert!(
                        matches!(check.error, Some(Error::InvalidInput { .. })),
                        "{file}: {name}: input {k}: {bad}"
                    );
                    assert!(check.valid, "{file}: {name}: input {k}: {bad}");
                    assert_eq!(c::rm_stability_error_kind(check.code), 1);
                    named += usize::from(check.code == 1 + 256 * i32::try_from(k + 1).unwrap());
                    invalid += 1;
                }
            }
            null += nulls(name, &values).unwrap();
        }
        assert_eq!(seen.len(), 21);
        assert_eq!((invalid, null), (204, 23));
        println!(
            "{file}: {invalid} non-finite, {named} name replaced argument, {null} null outputs"
        );
    }
    println!("input_checks: {:.6} seconds", start.elapsed().as_secs_f64());
}
