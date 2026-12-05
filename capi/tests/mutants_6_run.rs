//! Check execution-boundary results at the included and excluded load boundaries.
use core::ffi::{CStr, c_char};
use core::ptr::null_mut;
use ricemath_stability::{Error, beamcolumn};
use ricemath_stability_capi as capi;

fn dirty_detail() -> capi::RmStabilityErrorDetail {
    capi::RmStabilityErrorDetail {
        code: -1,
        set: u32::MAX,
        expected: 9,
        found: 9,
        index: 9,
        expected_value: 9.0,
        found_value: 9.0,
        field: [1; 32],
        reason: [1; 128],
    }
}

fn assert_text<const N: usize>(actual: &[c_char; N], expected: &str) {
    let bytes = actual.map(|b| u8::from_ne_bytes(b.to_ne_bytes()));
    assert!(expected.len() < N);
    assert_eq!(bytes.get(..expected.len()), Some(expected.as_bytes()));
    assert!(bytes.iter().skip(expected.len()).all(|b| *b == 0));
}

fn assert_detail(d: &capi::RmStabilityErrorDetail, code: i32, field: &str, reason: &str) {
    assert_eq!(d.code, code);
    assert_eq!(d.set, 0);
    assert_eq!((d.expected, d.found, d.index), (0, 0, 0));
    assert_eq!(d.expected_value.to_bits(), 0);
    assert_eq!(d.found_value.to_bits(), 0);
    assert_text(&d.field, field);
    assert_text(&d.reason, reason);
}

fn assert_kind(code: i32, kind: i32, expected: &CStr) {
    assert_eq!(code & 255, kind);
    assert_eq!(capi::rm_stability_error_kind(code), kind);
    // SAFETY: the export returns a static NUL-terminated string.
    let name = unsafe { CStr::from_ptr(capi::rm_stability_error_kind_name(code)) };
    assert_eq!(name, expected);
}

macro_rules! load_boundary {
    ($test:ident, $t:ty, $export:ident) => {
        #[test]
        fn $test() {
            // Given an included zero load or an interior load, when C runs the
            // core, then it preserves result bits and clears every detail field.
            for p in [0.0, 0.5] {
                let expected = beamcolumn::amplification_uniform_load::<$t>(p).unwrap();
                let mut out: $t = -7.5;
                let mut detail = dirty_detail();
                // SAFETY: output and detail are separate, aligned, writable locals.
                let code = unsafe { capi::$export(p, &raw mut out, &raw mut detail) };
                assert_eq!(code, 0);
                assert_kind(code, 0, c"ok");
                assert_eq!(out.to_bits(), expected.to_bits());
                assert_detail(&detail, 0, "", "");

                out = -7.5;
                // SAFETY: output is writable; null detail is permitted.
                let code = unsafe { capi::$export(p, &raw mut out, null_mut()) };
                assert_eq!(code, 0);
                assert_eq!(out.to_bits(), expected.to_bits());
            }

            // Given the excluded upper boundary, when the core rejects it,
            // then C preserves output and exposes the same field and reason.
            let error = beamcolumn::amplification_uniform_load::<$t>(1.0).unwrap_err();
            let Error::InvalidInput { name, reason } = error else {
                panic!("expected an input error, got {error:?}");
            };
            let mut out: $t = -7.5;
            let original = out.to_bits();
            let mut detail = dirty_detail();
            // SAFETY: output and detail are separate, aligned, writable locals.
            let code = unsafe { capi::$export(1.0, &raw mut out, &raw mut detail) };
            assert_eq!(code, 257);
            assert_kind(code, 1, c"invalid_input");
            assert_detail(&detail, code, name, reason);
            assert_eq!(out.to_bits(), original);

            // Given invalid input and null output, when C checks pointers,
            // then the pointer error takes precedence over the input error.
            detail = dirty_detail();
            // SAFETY: null output is permitted; detail is an aligned, writable local.
            let code = unsafe { capi::$export(1.0, null_mut(), &raw mut detail) };
            assert_eq!(code, 516);
            assert_kind(code, 4, c"null_pointer");
            assert_detail(&detail, code, "out", "the pointer is null");
        }
    };
}

load_boundary!(
    load_f64_run_boundary,
    f64,
    rm_stability_amplification_uniform_load
);
load_boundary!(
    load_f32_run_boundary,
    f32,
    rm_stability_amplification_uniform_load_f32
);

#[test]
fn all_kind_names_ignore_argument_position() {
    // Given all defined kinds and an unknown kind, when position bits are
    // present, then both exported helpers return the exact kind and name.
    for (kind, name) in [
        (0, c"ok"),
        (1, c"invalid_input"),
        (2, c"not_finite"),
        (3, c"not_converged"),
        (4, c"null_pointer"),
        (5, c"panic"),
        (6, c"unknown_error"),
        (255, c"unknown"),
    ] {
        for position_bits in [0, 256, 1024, 65536] {
            assert_kind(position_bits + kind, kind, name);
        }
    }
}
