//! Check paired C results and boundary errors with std and without default features.
use core::ffi::{CStr, c_char};
use core::ptr::null_mut;
use ricemath_stability::{Error, alignment};
use ricemath_stability_capi as capi;

fn dirty_detail() -> capi::RmStabilityErrorDetail {
    capi::RmStabilityErrorDetail {
        code: -1,
        set: u32::MAX,
        expected: 7,
        found: 7,
        index: 7,
        expected_value: 7.0,
        found_value: 7.0,
        field: [1; 32],
        reason: [1; 128],
    }
}

fn assert_text<const N: usize>(actual: &[c_char; N], expected: &str) {
    let bytes = actual.map(|c| u8::from_ne_bytes(c.to_ne_bytes()));
    assert!(expected.len() < N);
    assert_eq!(bytes.get(..expected.len()), Some(expected.as_bytes()));
    assert!(bytes.iter().skip(expected.len()).all(|byte| *byte == 0));
}

fn assert_detail(detail: &capi::RmStabilityErrorDetail, code: i32, field: &str, reason: &str) {
    assert_eq!(detail.code, code);
    assert_eq!(detail.set, 0);
    assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
    assert_eq!(detail.expected_value.to_bits(), 0);
    assert_eq!(detail.found_value.to_bits(), 0);
    assert_text(&detail.field, field);
    assert_text(&detail.reason, reason);
}

fn assert_kind(code: i32, kind: i32, expected: &CStr) {
    assert_eq!(code & 255, kind);
    assert_eq!(capi::rm_stability_error_kind(code), kind);
    // SAFETY: the export returns a static NUL-terminated string.
    let actual = unsafe { CStr::from_ptr(capi::rm_stability_error_kind_name(code)) };
    assert_eq!(actual, expected);
}

macro_rules! pair_boundary {
    ($test:ident, $t:ty, $export:ident) => {
        #[test]
        fn $test() {
            // Given zero and positive loads, when the paired C export runs,
            // then both outputs have the core bits and dirty detail is cleared.
            for p in [0.0, 0.5] {
                let expected = alignment::stability_functions::<$t>(p).unwrap();
                let [mut out, mut cross]: [$t; 2] = [-7.5, -8.5];
                let mut detail = dirty_detail();
                let d = &raw mut detail;
                // SAFETY: both outputs and detail are separate aligned writable locals.
                let code = unsafe { capi::$export(p, &raw mut out, &raw mut cross, d) };
                assert_eq!(code, 0);
                assert_kind(code, 0, c"ok");
                assert_eq!(
                    [out.to_bits(), cross.to_bits()],
                    expected.map(<$t>::to_bits)
                );
                assert_detail(&detail, 0, "", "");

                // SAFETY: both outputs are writable; null detail is permitted.
                let code = unsafe { capi::$export(p, &raw mut out, &raw mut cross, null_mut()) };
                assert_eq!(code, 0);
                assert_eq!(
                    [out.to_bits(), cross.to_bits()],
                    expected.map(<$t>::to_bits)
                );
            }

            // Given excluded load boundaries, when the core rejects the input,
            // then C preserves both outputs and returns the exact error detail.
            for p in [-<$t>::MIN_POSITIVE, 4.0, <$t>::NAN] {
                let error = alignment::stability_functions::<$t>(p).unwrap_err();
                assert!(matches!(error, Error::InvalidInput { .. }));
                let Error::InvalidInput { name, reason } = error else {
                    return;
                };
                let [mut out, mut cross]: [$t; 2] = [-7.5, -8.5];
                let original = [out.to_bits(), cross.to_bits()];
                let mut detail = dirty_detail();
                let d = &raw mut detail;
                // SAFETY: both outputs and detail are separate aligned writable locals.
                let code = unsafe { capi::$export(p, &raw mut out, &raw mut cross, d) };
                assert_eq!(code, 257);
                assert_kind(code, 1, c"invalid_input");
                assert_eq!([out.to_bits(), cross.to_bits()], original);
                assert_detail(&detail, code, name, reason);
            }

            // Given either missing output and invalid input, when C checks pointers,
            // then it reports that output position before evaluating the core.
            for missing in 0..2 {
                let [mut out, mut cross]: [$t; 2] = [-7.5, -8.5];
                let original = [out.to_bits(), cross.to_bits()];
                let mut detail = dirty_detail();
                let (a, b, expected_code, field) = if missing == 0 {
                    (null_mut(), &raw mut cross, 516, "out_k")
                } else {
                    (&raw mut out, null_mut(), 772, "out_m")
                };
                // SAFETY: outputs are null or writable; detail is a separate writable local.
                let code = unsafe { capi::$export(4.0, a, b, &raw mut detail) };
                assert_eq!(code, expected_code);
                assert_kind(code, 4, c"null_pointer");
                assert_detail(&detail, code, field, "the pointer is null");
                assert_eq!([out.to_bits(), cross.to_bits()], original);
            }
        }
    };
}

pair_boundary!(
    paired_f64_run_boundary,
    f64,
    rm_stability_stability_functions
);
pair_boundary!(
    paired_f32_run_boundary,
    f32,
    rm_stability_stability_functions_f32
);

#[test]
fn all_error_kind_names_preserve_only_the_low_byte() {
    // Given every kind and nonzero upper bits, when exported helpers decode it,
    // then they return the exact kind and NUL-terminated kind name.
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
        for upper in [0, 256, 65_536, i32::MIN] {
            assert_kind(upper + kind, kind, name);
        }
    }
}
