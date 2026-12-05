//! Check scalar C execution, core errors and output preservation in both feature modes.
use core::ffi::{CStr, c_char};
use core::ptr::null_mut;
use ricemath_stability::{Error, euler};
use ricemath_stability_capi as capi;

fn dirty_detail() -> capi::RmStabilityErrorDetail {
    capi::RmStabilityErrorDetail {
        code: -1,
        set: u32::MAX,
        expected: 19,
        found: 19,
        index: 19,
        expected_value: 19.0,
        found_value: 19.0,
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
    // SAFETY: this export returns a static NUL-terminated string.
    let name = unsafe { CStr::from_ptr(capi::rm_stability_error_kind_name(code)) };
    assert_eq!(name, expected);
}

macro_rules! scalar_boundary {
    ($test:ident, $t:ty, $export:ident) => {
        #[test]
        fn $test() {
            // Given valid scalar inputs, when C runs the core, then its output
            // has the core bits and all previously dirty detail members are zero.
            let mut out: $t = -7.5;
            let original = out.to_bits();
            let mut detail = dirty_detail();
            let expected = euler::euler_load::<$t>(200_000.0, 8.0, 3.0).unwrap();
            // SAFETY: output and detail are separate aligned writable locals.
            let code = unsafe { capi::$export(200_000.0, 8.0, 3.0, &raw mut out, &raw mut detail) };
            assert_eq!(code, 0);
            assert_kind(code, 0, c"ok");
            assert_eq!(out.to_bits(), expected.to_bits());
            assert_detail(&detail, 0, "", "");

            // Given a zero boundary in each argument or overflowing result,
            // when the core rejects the inputs, then C preserves output bits
            // and reports the exact code, kind, field and reason.
            for (args, expected_code) in [
                ([0.0, 8.0, 3.0], 257),
                ([200_000.0, 0.0, 3.0], 513),
                ([200_000.0, 8.0, 0.0], 769),
                ([<$t>::MAX, <$t>::MAX, 1.0], 2),
            ] {
                let [e, i, l_eff] = args;
                let error = euler::euler_load::<$t>(e, i, l_eff).unwrap_err();
                let (kind, kind_name, field, reason) = match error {
                    Error::InvalidInput { name, reason } => (1, c"invalid_input", name, reason),
                    _ => {
                        assert_eq!(error, Error::NotFinite);
                        (2, c"not_finite", "", "")
                    }
                };
                out = -7.5;
                detail = dirty_detail();
                // SAFETY: output and detail are separate aligned writable locals.
                let code = unsafe { capi::$export(e, i, l_eff, &raw mut out, &raw mut detail) };
                assert_eq!(code, expected_code);
                assert_kind(code, kind, kind_name);
                assert_eq!(out.to_bits(), original);
                assert_detail(&detail, code, field, reason);

                // SAFETY: output is writable and null detail is permitted.
                let code = unsafe { capi::$export(e, i, l_eff, &raw mut out, null_mut()) };
                assert_eq!(code, expected_code);
                assert_eq!(out.to_bits(), original);
            }

            // Given invalid inputs and a null output, when C checks pointers,
            // then it reports the output position before invoking the core.
            detail = dirty_detail();
            // SAFETY: null output is permitted; detail is aligned and writable.
            let code = unsafe { capi::$export(0.0, 0.0, 0.0, null_mut(), &raw mut detail) };
            assert_eq!(code, 1028);
            assert_kind(code, 4, c"null_pointer");
            assert_detail(&detail, code, "out", "the pointer is null");
        }
    };
}

scalar_boundary!(scalar_f64_run_boundary, f64, rm_stability_euler_load);
scalar_boundary!(scalar_f32_run_boundary, f32, rm_stability_euler_load_f32);

#[test]
fn every_kind_name_ignores_position_bits() {
    // Given each kind and signed position bits, when exported helpers decode
    // the code, then the exact low byte and static kind name are preserved.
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
        for position_bits in [0, 256, 65_536, i32::MIN] {
            assert_kind(position_bits + kind, kind, name);
        }
    }
}
