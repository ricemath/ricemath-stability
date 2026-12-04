//! Regression tests for C execution and the exported error-kind contract.
use core::ffi::{CStr, c_char};
use core::ptr::null_mut;
use ricemath_stability::{Error, euler};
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

fn assert_text<const N: usize>(text: &[c_char; N], expected: &str) {
    let bytes = text.map(|b| u8::from_ne_bytes(b.to_ne_bytes()));
    assert_eq!(bytes.get(..expected.len()), Some(expected.as_bytes()));
    assert!(bytes.iter().skip(expected.len()).all(|b| *b == 0));
    assert!(expected.len() < N);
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
fn every_kind_has_exact_code_and_exported_name() {
    for (kind, expected) in [
        (0, c"ok"),
        (1, c"invalid_input"),
        (2, c"not_finite"),
        (3, c"not_converged"),
        (4, c"null_pointer"),
        (5, c"panic"),
        (6, c"unknown_error"),
        (7, c"unknown"),
        (255, c"unknown"),
    ] {
        for high_bits in [0, 256, 1024, i32::MIN, -256] {
            let code = high_bits | kind;
            assert_eq!(capi::rm_stability_error_kind(code), kind);
            let pointer = capi::rm_stability_error_kind_name(code);
            assert!(!pointer.is_null());
            // SAFETY: the exported function returns a static NUL-terminated C string.
            assert_eq!(unsafe { CStr::from_ptr(pointer) }, expected);
        }
    }
}

#[test]
fn run_preserves_core_results_and_boundary_errors() {
    let mut out = -7.5_f64;
    let mut detail = dirty_detail();
    let expected = euler::euler_load(200_000.0_f64, 1e6, 3000.0).unwrap();
    // SAFETY: output and detail are separate aligned writable values.
    let code = unsafe {
        capi::rm_stability_euler_load(200_000.0, 1e6, 3000.0, &raw mut out, &raw mut detail)
    };
    assert_eq!(code, 0);
    assert_eq!(out.to_bits(), expected.to_bits());
    assert_detail(&detail, 0, "", "");

    for (e, inertia, length, code) in [
        (0.0, 1.0, 1.0, 257),
        (1.0, 0.0, 1.0, 513),
        (1.0, 1.0, 0.0, 769),
        (f64::MAX, f64::MAX, 1.0, 2),
    ] {
        let error = euler::euler_load(e, inertia, length).unwrap_err();
        assert!(matches!(
            error,
            Error::InvalidInput { .. } | Error::NotFinite
        ));
        let (field, reason) = match error {
            Error::InvalidInput { name, reason } => (name, reason),
            Error::NotFinite => ("", ""),
            _ => ("", ""),
        };
        out = -7.5;
        detail = dirty_detail();
        // SAFETY: output and detail are separate aligned writable values.
        let actual = unsafe {
            capi::rm_stability_euler_load(e, inertia, length, &raw mut out, &raw mut detail)
        };
        assert_eq!(actual, code);
        assert_eq!(capi::rm_stability_error_kind(actual), code & 255);
        assert_eq!(out.to_bits(), (-7.5_f64).to_bits());
        assert_detail(&detail, code, field, reason);
        // SAFETY: the output is writable and null detail is permitted.
        assert_eq!(
            unsafe { capi::rm_stability_euler_load(e, inertia, length, &raw mut out, null_mut()) },
            code
        );
        assert_eq!(out.to_bits(), (-7.5_f64).to_bits());
    }

    // SAFETY: null output is permitted; detail is aligned and writable.
    let code = unsafe { capi::rm_stability_euler_load(0.0, 1.0, 1.0, null_mut(), &raw mut detail) };
    assert_eq!(code, 1028);
    assert_eq!(capi::rm_stability_error_kind(code), 4);
    assert_detail(&detail, code, "out", "the pointer is null");
}
