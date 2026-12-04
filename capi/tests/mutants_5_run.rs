//! Preserve scalar results and overflow errors through the C execution boundary.
use core::ffi::{CStr, c_char};
use core::ptr::null_mut;
use ricemath_stability::{Error, euler};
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

fn assert_kind(code: i32, kind: i32, name: &CStr) {
    assert_eq!(code & 255, kind);
    assert_eq!(capi::rm_stability_error_kind(code), kind);
    // SAFETY: the exported helper returns a static NUL-terminated string.
    let actual = unsafe { CStr::from_ptr(capi::rm_stability_error_kind_name(code)) };
    assert_eq!(actual, name);
}

macro_rules! scalar_boundary {
    ($test:ident, $t:ty, $export:ident) => {
        #[test]
        fn $test() {
            // Given valid inputs, when the C boundary runs the core, then status,
            // output bits, and the entire cleared detail match the core contract.
            let expected = euler::euler_load::<$t>(3.0, 2.0, 4.0).unwrap();
            let mut out: $t = -7.5;
            let mut detail = dirty_detail();
            // SAFETY: output and detail are separate, aligned, writable locals.
            let code = unsafe { capi::$export(3.0, 2.0, 4.0, &raw mut out, &raw mut detail) };
            assert_eq!(code, 0);
            assert_kind(code, 0, c"ok");
            assert_eq!(out.to_bits(), expected.to_bits());
            assert_detail(&detail, 0, "", "");

            // Given valid inputs and omitted detail, when C runs, then output
            // still has the core result's bits.
            out = -7.5;
            // SAFETY: output is writable and null detail is permitted.
            let code = unsafe { capi::$export(3.0, 2.0, 4.0, &raw mut out, null_mut()) };
            assert_eq!(code, 0);
            assert_eq!(out.to_bits(), expected.to_bits());

            // Given the excluded zero length, when the core rejects it, then C
            // preserves output and reports the exact position, field, and reason.
            let error = euler::euler_load::<$t>(3.0, 2.0, 0.0).unwrap_err();
            let Error::InvalidInput { name, reason } = error else {
                panic!("expected invalid input, got {error:?}");
            };
            out = -7.5;
            let original = out.to_bits();
            detail = dirty_detail();
            // SAFETY: output and detail are separate, aligned, writable locals.
            let code = unsafe { capi::$export(3.0, 2.0, 0.0, &raw mut out, &raw mut detail) };
            assert_eq!(code, 769);
            assert_kind(code, 1, c"invalid_input");
            assert_detail(&detail, code, name, reason);
            assert_eq!(out.to_bits(), original);

            // Given finite inputs whose result overflows, when the core fails,
            // then C keeps the output and exposes NotFinite without position bits.
            assert_eq!(
                euler::euler_load::<$t>(<$t>::MAX, <$t>::MAX, 1.0),
                Err(Error::NotFinite)
            );
            detail = dirty_detail();
            // SAFETY: output and detail are separate, aligned, writable locals.
            let code = unsafe {
                capi::$export(<$t>::MAX, <$t>::MAX, 1.0, &raw mut out, &raw mut detail)
            };
            assert_eq!(code, 2);
            assert_kind(code, 2, c"not_finite");
            assert_detail(&detail, code, "", "");
            assert_eq!(out.to_bits(), original);

            // Given null output and invalid input, when C checks pointers first,
            // then it reports the output position rather than a core input error.
            detail = dirty_detail();
            // SAFETY: null output is permitted; detail is an aligned writable local.
            let code = unsafe { capi::$export(3.0, 2.0, 0.0, null_mut(), &raw mut detail) };
            assert_eq!(code, 1028);
            assert_kind(code, 4, c"null_pointer");
            assert_detail(&detail, code, "out", "the pointer is null");
        }
    };
}

scalar_boundary!(scalar_f64_run_contract, f64, rm_stability_euler_load);
scalar_boundary!(scalar_f32_run_contract, f32, rm_stability_euler_load_f32);

#[test]
fn every_exported_kind_with_position_bits() {
    // Given each kind and an unknown low byte, when position bits are present,
    // then both exported helpers retain the exact kind and name.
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
