//! Preserve paired core results and errors through both execution-boundary configurations.
use core::ffi::{CStr, c_char};
use ricemath_stability::{Error, alignment};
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

#[test]
fn exported_kind_codes_and_names() {
    // Given every defined kind, when argument-position bits are present, then the
    // exported helpers return the exact low byte and the static kind name.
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
        for position_bits in [0, 256, 768, 65536] {
            let code = position_bits + kind;
            assert_eq!(capi::rm_stability_error_kind(code), kind);
            // SAFETY: the exported function returns a static NUL-terminated string.
            let actual = unsafe { CStr::from_ptr(capi::rm_stability_error_kind_name(code)) };
            assert_eq!(actual, name);
        }
    }
}

macro_rules! pair_boundary {
    ($test:ident, $t:ty, $export:ident) => {
        #[test]
        fn $test() {
            // Given the included zero boundary or an interior load, when C calls
            // the core, then both output bits match and every detail field clears.
            for p in [0.0, 0.5] {
                let [expected_a, expected_b] = alignment::stability_functions::<$t>(p).unwrap();
                let (mut a, mut b): ($t, $t) = (-7.5, -8.5);
                let mut detail = dirty_detail();
                // SAFETY: both outputs and detail are separate writable local values.
                let code = unsafe { capi::$export(p, &raw mut a, &raw mut b, &raw mut detail) };
                assert_eq!(code, 0);
                assert_detail(&detail, 0, "", "");
                assert_eq!(
                    (a.to_bits(), b.to_bits()),
                    (expected_a.to_bits(), expected_b.to_bits())
                );
                // SAFETY: outputs are writable, separate locals; null detail is permitted.
                let code =
                    unsafe { capi::$export(p, &raw mut a, &raw mut b, core::ptr::null_mut()) };
                assert_eq!(code, 0);
                assert_eq!(
                    (a.to_bits(), b.to_bits()),
                    (expected_a.to_bits(), expected_b.to_bits())
                );
            }

            // Given the excluded upper boundary, when the core rejects it, then C
            // preserves both outputs and exposes the core field and reason.
            let error = alignment::stability_functions::<$t>(4.0).unwrap_err();
            let Error::InvalidInput { name, reason } = error else {
                panic!("expected a core input error, got {error:?}");
            };
            let (mut a, mut b): ($t, $t) = (-7.5, -8.5);
            let original = (a.to_bits(), b.to_bits());
            let mut detail = dirty_detail();
            // SAFETY: both outputs and detail are separate writable local values.
            let code = unsafe { capi::$export(4.0, &raw mut a, &raw mut b, &raw mut detail) };
            assert_eq!(code, 257);
            assert_detail(&detail, code, name, reason);
            assert_eq!((a.to_bits(), b.to_bits()), original);

            // Given a null second output and invalid input, when C validates pointers,
            // then the pointer error wins and the first output remains untouched.
            // SAFETY: null output is permitted; first output and detail are writable locals.
            let code =
                unsafe { capi::$export(4.0, &raw mut a, core::ptr::null_mut(), &raw mut detail) };
            assert_eq!(code, 772);
            assert_detail(&detail, code, "out_m", "the pointer is null");
            assert_eq!(a.to_bits(), original.0);
        }
    };
}

pair_boundary!(
    paired_f64_execution_boundary,
    f64,
    rm_stability_stability_functions
);
pair_boundary!(
    paired_f32_execution_boundary,
    f32,
    rm_stability_stability_functions_f32
);
