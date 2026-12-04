//! Exercise the C execution boundary with paired results in both feature modes.
use core::ffi::{CStr, c_char};
use ricemath_stability::{Error, plate};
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

fn assert_status(code: i32, expected: i32, name: &CStr) {
    assert_eq!(code, expected);
    assert_eq!(capi::rm_stability_error_kind(code), expected & 255);
    let pointer = capi::rm_stability_error_kind_name(code);
    // SAFETY: the exported function returns a static NUL-terminated string.
    let actual = unsafe { CStr::from_ptr(pointer) };
    assert_eq!(actual, name);
}

macro_rules! paired_result {
    ($test:ident, $t:ty, $export:ident) => {
        #[test]
        fn $test() {
            // Given separate C outputs, when the core succeeds, both output bits and the
            // entire cleared detail must match; a fabricated default result is rejected.
            for alpha in [0.5, 1.0, 2.5] {
                let [expected_k, expected_m] = plate::plate_k_compression::<$t>(alpha).unwrap();
                let mut out_k: $t = -7.5;
                let mut out_m: $t = -8.5;
                let mut d = dirty_detail();
                // SAFETY: outputs and detail are separate aligned writable local values.
                let code = unsafe {
                    // SAFETY: outputs and detail are separate writable local values.
                    capi::$export(alpha, &raw mut out_k, &raw mut out_m, &raw mut d)
                };
                assert_status(code, 0, c"ok");
                assert_eq!(out_k.to_bits(), expected_k.to_bits());
                assert_eq!(out_m.to_bits(), expected_m.to_bits());
                assert_detail(&d, 0, "", "");
            }

            // Given alpha exactly at its excluded lower bound, when the core fails,
            // the C error preserves its field and reason and leaves both outputs alone.
            let error = plate::plate_k_compression::<$t>(0.0).unwrap_err();
            let Error::InvalidInput { name, reason } = error else {
                assert!(matches!(error, Error::InvalidInput { .. }));
                return;
            };
            let marker_k: $t = -7.5;
            let marker_m: $t = -8.5;
            let mut out_k = marker_k;
            let mut out_m = marker_m;
            let mut d = dirty_detail();
            // SAFETY: outputs and detail are separate aligned writable local values.
            let code = unsafe { capi::$export(0.0, &raw mut out_k, &raw mut out_m, &raw mut d) };
            assert_status(code, 257, c"invalid_input");
            assert_detail(&d, 257, name, reason);
            assert_eq!(out_k.to_bits(), marker_k.to_bits());
            assert_eq!(out_m.to_bits(), marker_m.to_bits());

            // Given a null second output and invalid alpha, pointer validation wins.
            // SAFETY: the first output and detail are writable; a null output is permitted.
            let code = unsafe {
                // SAFETY: output and detail are writable; null second output is permitted.
                capi::$export(0.0, &raw mut out_k, core::ptr::null_mut(), &raw mut d)
            };
            assert_status(code, 772, c"null_pointer");
            assert_detail(&d, 772, "out_m", "the pointer is null");
            assert_eq!(out_k.to_bits(), marker_k.to_bits());
        }
    };
}

paired_result!(
    paired_f64_results_and_errors,
    f64,
    rm_stability_plate_k_compression
);
paired_result!(
    paired_f32_results_and_errors,
    f32,
    rm_stability_plate_k_compression_f32
);
