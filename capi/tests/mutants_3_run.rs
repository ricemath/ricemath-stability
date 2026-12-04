//! Check the execution boundary at the accepted and excluded axial-load limits.
use core::ffi::{CStr, c_char};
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

fn assert_status(detail: &capi::RmStabilityErrorDetail, code: i32, name: &CStr) {
    assert_eq!(detail.code, code);
    assert_eq!(capi::rm_stability_error_kind(code), code & 255);
    // SAFETY: the exported function returns a static NUL-terminated string.
    let actual = unsafe { CStr::from_ptr(capi::rm_stability_error_kind_name(code)) };
    assert_eq!(actual, name);
    assert_eq!(detail.set, 0);
    assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
    assert_eq!(detail.expected_value.to_bits(), 0);
    assert_eq!(detail.found_value.to_bits(), 0);
}

macro_rules! load_limits {
    ($test:ident, $t:ty, $export:ident) => {
        #[test]
        fn $test() {
            // Given an accepted load limit, when C runs the core, then its exact result
            // and cleared detail survive, including when detail is omitted.
            for p in [0.0, 0.5] {
                let expected = beamcolumn::amplification_point_load::<$t>(p).unwrap();
                let mut out: $t = -7.5;
                let mut detail = dirty_detail();
                // SAFETY: output and detail are separate aligned writable local values.
                let code = unsafe { capi::$export(p, &raw mut out, &raw mut detail) };
                assert_eq!(code, 0);
                assert_status(&detail, code, c"ok");
                assert_text(&detail.field, "");
                assert_text(&detail.reason, "");
                assert_eq!(out.to_bits(), expected.to_bits());
                out = -7.5;
                // SAFETY: output is writable and a null detail is permitted.
                let code = unsafe { capi::$export(p, &raw mut out, core::ptr::null_mut()) };
                assert_eq!(code, 0);
                assert_eq!(out.to_bits(), expected.to_bits());
            }

            // Given the excluded Euler limit, when C runs the core, then it returns
            // the exact error and preserves the output instead of fabricating success.
            let error = beamcolumn::amplification_point_load::<$t>(1.0).unwrap_err();
            let Error::InvalidInput { name, reason } = error else {
                assert!(matches!(error, Error::InvalidInput { .. }));
                return;
            };
            let marker: $t = -7.5;
            let mut out = marker;
            let mut detail = dirty_detail();
            // SAFETY: output and detail are separate aligned writable local values.
            let code = unsafe { capi::$export(1.0, &raw mut out, &raw mut detail) };
            assert_eq!(code, 257);
            assert_status(&detail, code, c"invalid_input");
            assert_text(&detail.field, name);
            assert_text(&detail.reason, reason);
            assert_eq!(out.to_bits(), marker.to_bits());

            // Given invalid input and a null output, pointer validation takes precedence.
            // SAFETY: null output is permitted and detail is aligned and writable.
            let code = unsafe { capi::$export(1.0, core::ptr::null_mut(), &raw mut detail) };
            assert_eq!(code, 516);
            assert_status(&detail, code, c"null_pointer");
            assert_text(&detail.field, "out");
            assert_text(&detail.reason, "the pointer is null");
        }
    };
}

load_limits!(
    point_load_f64_limits,
    f64,
    rm_stability_amplification_point_load
);
load_limits!(
    point_load_f32_limits,
    f32,
    rm_stability_amplification_point_load_f32
);
