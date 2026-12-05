//! Check paired C outputs and details through both execution-boundary configurations.
use core::ffi::{CStr, c_char};
use core::ptr::null_mut;
use ricemath_stability::{Error, alignment};
use ricemath_stability_capi as capi;

fn dirty_detail() -> capi::RmStabilityErrorDetail {
    capi::RmStabilityErrorDetail {
        code: -1,
        set: u32::MAX,
        expected: 11,
        found: 11,
        index: 11,
        expected_value: 11.0,
        found_value: 11.0,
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

macro_rules! pair_boundary {
    ($test:ident, $t:ty, $export:ident) => {
        #[test]
        fn $test() {
            // Given zero or interior load, when C runs the core, then both
            // output bit patterns match and every detail member is cleared.
            for p in [0.0, 0.5] {
                let expected = alignment::stability_functions::<$t>(p).unwrap();
                let [mut first, mut second]: [$t; 2] = [-7.5, -9.5];
                let mut detail = dirty_detail();
                let code =
                    // SAFETY: both outputs and detail are separate aligned writable locals.
                    unsafe { capi::$export(p, &raw mut first, &raw mut second, &raw mut detail) };
                assert_eq!(code, 0);
                assert_kind(code, 0, c"ok");
                assert_eq!(
                    [first.to_bits(), second.to_bits()],
                    expected.map(<$t>::to_bits)
                );
                assert_detail(&detail, 0, "", "");

                first = -7.5;
                second = -9.5;
                // SAFETY: both outputs are writable locals; null detail is permitted.
                let code = unsafe { capi::$export(p, &raw mut first, &raw mut second, null_mut()) };
                assert_eq!(code, 0);
                assert_eq!(
                    [first.to_bits(), second.to_bits()],
                    expected.map(<$t>::to_bits)
                );
            }

            // Given the excluded upper bound, when the core rejects it, then
            // C preserves both outputs and returns the core field and reason.
            let error = alignment::stability_functions::<$t>(4.0).unwrap_err();
            let Error::InvalidInput { name, reason } = error else {
                panic!("expected an input error, got {error:?}");
            };
            let [mut first, mut second]: [$t; 2] = [-7.5, -9.5];
            let original = [first.to_bits(), second.to_bits()];
            let mut detail = dirty_detail();
            let code =
                // SAFETY: both outputs and detail are separate aligned writable locals.
                unsafe { capi::$export(4.0, &raw mut first, &raw mut second, &raw mut detail) };
            assert_eq!(code, 257);
            assert_kind(code, 1, c"invalid_input");
            assert_detail(&detail, code, name, reason);
            assert_eq!([first.to_bits(), second.to_bits()], original);

            // Given a null second output and invalid input, when C checks
            // pointers, then it reports that pointer before invoking the core.
            detail = dirty_detail();
            // SAFETY: first and detail are writable; the null output is permitted.
            let code = unsafe { capi::$export(4.0, &raw mut first, null_mut(), &raw mut detail) };
            assert_eq!(code, 772);
            assert_kind(code, 4, c"null_pointer");
            assert_detail(&detail, code, "out_m", "the pointer is null");
            assert_eq!([first.to_bits(), second.to_bits()], original);
        }
    };
}

pair_boundary!(pair_f64_run_boundary, f64, rm_stability_stability_functions);
pair_boundary!(
    pair_f32_run_boundary,
    f32,
    rm_stability_stability_functions_f32
);

#[test]
fn exact_kind_names_with_and_without_position() {
    // Given every defined kind, when position bits vary, then the exported
    // helpers return the exact low byte and the exact NUL-terminated name.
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
        for high_bits in [0, 256, 1024, 65536] {
            assert_kind(high_bits + kind, kind, name);
        }
    }
}
