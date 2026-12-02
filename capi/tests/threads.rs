//! Compare concurrent C calls with a single-thread replay, including caller-owned details.
#![cfg(test)]

use ricemath_stability::Float;
use ricemath_stability_capi::{self as c, RmStabilityErrorDetail};

#[derive(Debug)]
struct Row {
    function: &'static str,
    args: Vec<f64>,
    narrow: bool,
}

#[derive(Debug, PartialEq)]
struct Outcome {
    code: i32,
    bits: Vec<u64>,
    detail: RmStabilityErrorDetail,
    detail_bits: [u64; 2],
}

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

fn rows(text: &'static str, narrow: bool) -> Vec<Row> {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
    let [function, args, error] =
        ["function", "args", "error"].map(|name| columns.iter().position(|c| *c == name).unwrap());
    lines
        .filter_map(|line| {
            let fields: Vec<_> = line.split('\t').collect();
            (matches!(
                fields[function],
                "euler_load" | "secant_yield_stress" | "plate_k_biaxial" | "ltb_length"
            ) || fields[error] == "NotFinite")
                .then(|| Row {
                    function: fields[function],
                    args: fields[args]
                        .split(',')
                        .map(|v| v.parse().unwrap())
                        .collect(),
                    narrow,
                })
        })
        .collect()
}

macro_rules! calls {
    ($(($name:literal, $c64:ident, $c32:ident, [$($arg:ident),+], [$($out:ident),+]));+ $(;)?) => {
        fn run(row: &Row) -> Outcome {
            $(if row.function == $name {
                return if row.narrow {
                    calls!(@call row, f32, $c32, 0x7fc0_dead, [$($arg),+], [$($out),+])
                } else {
                    calls!(@call row, f64, $c64, 0x7ff8_dead_beef_0001, [$($arg),+], [$($out),+])
                };
            })+
            unreachable!("unsupported fixture function: {}", row.function)
        }
    };
    (@call $row:ident, $t:ty, $c:ident, $marker:literal, [$($arg:ident),+], [$($out:ident),+]) => {{
        let mut args = $row.args.iter().copied();
        $(let $arg = <$t as Float>::from_f64(args.next().unwrap());)+
        assert!(args.next().is_none());
        $(let mut $out = <$t>::from_bits($marker);)+
        let mut d = detail(true);
        // SAFETY: outputs and detail are distinct writable locals owned by this call.
        let code = unsafe { c::$c($($arg,)+ $(&raw mut $out,)+ &raw mut d) };
        if code == 0 {
            assert_eq!(d, detail(false));
            assert_eq!([d.expected_value.to_bits(), d.found_value.to_bits()], [0, 0]);
        }
        Outcome {
            code,
            bits: vec![$(u64::from($out.to_bits())),+],
            detail: d,
            detail_bits: [d.expected_value.to_bits(), d.found_value.to_bits()],
        }
    }};
}

calls! {
    ("euler_load", rm_stability_euler_load, rm_stability_euler_load_f32, [e, i, l_eff], [out]);
    ("secant_yield_stress", rm_stability_secant_yield_stress, rm_stability_secant_yield_stress_f32,
        [yield_stress, e, slenderness, ecc], [out]);
    ("plate_k_biaxial", rm_stability_plate_k_biaxial, rm_stability_plate_k_biaxial_f32,
        [alpha, phi], [out_k, out_m]);
    ("ltb_length", rm_stability_ltb_length, rm_stability_ltb_length_f32,
        [e, g, iy, j, cw, m], [out]);
    ("euler_stress", rm_stability_euler_stress, rm_stability_euler_stress_f32,
        [e, slenderness], [out]);
    ("johnson_transition", rm_stability_johnson_transition, rm_stability_johnson_transition_f32,
        [yield_stress, e], [out]);
    ("plate_k_compression", rm_stability_plate_k_compression, rm_stability_plate_k_compression_f32,
        [alpha], [out_k, out_m]);
}

#[test]
fn concurrent_replay() {
    let mut rows = rows(include_str!("../../tests/fixtures/cases.tsv"), false);
    rows.extend(self::rows(
        include_str!("../../tests/fixtures/cases_f32.tsv"),
        true,
    ));
    let baseline: Vec<_> = rows.iter().map(run).collect();
    assert_eq!(baseline.iter().filter(|v| v.code == 2).count(), 4);
    for narrow in [false, true] {
        for name in [
            "euler_load",
            "secant_yield_stress",
            "plate_k_biaxial",
            "ltb_length",
        ] {
            assert!(
                rows.iter()
                    .zip(&baseline)
                    .any(|(r, v)| r.narrow == narrow && r.function == name && v.code == 0)
            );
            assert!(rows.iter().zip(&baseline).any(|(r, v)| r.narrow == narrow
                && r.function == name
                && c::rm_stability_error_kind(v.code) == 1));
        }
    }
    std::thread::scope(|scope| {
        for start in 0..4 {
            let rows = &rows;
            let baseline = &baseline;
            scope.spawn(move || {
                for _ in 0..3 {
                    for (row, want) in rows
                        .iter()
                        .zip(baseline)
                        .cycle()
                        .skip(start)
                        .take(rows.len())
                    {
                        assert_eq!(&run(row), want, "{row:?}");
                    }
                }
            });
        }
    });
    println!(
        "{} rows, 4 threads, 3 rounds, {} concurrent calls",
        rows.len(),
        rows.len() * 12
    );
}
