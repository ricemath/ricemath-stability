//! Check that `run` passes the core result of a call through to the C caller, in the std and
//! `no_std` builds: a `None` from `run` would give the panic code 5 and no output.
use core::ffi::CStr;
use core::ptr::null_mut;
use ricemath_stability::euler;
use ricemath_stability_capi as capi;

fn kind_name(code: i32) -> &'static str {
    // SAFETY: the exported function returns a pointer to a static nul-terminated string.
    unsafe { CStr::from_ptr(capi::rm_stability_error_kind_name(code)) }
        .to_str()
        .unwrap_or("")
}

#[test]
fn run_success_euler_stress_writes_core_bits_and_code_zero() {
    // Given valid inputs, when rm_stability_euler_stress runs, then the code is 0, the kind
    // name is the one of code 0 and the output has the bits of the core result.
    for (e, s) in [(2.0e11_f64, 50.0), (1.0, 1.0), (7.0e10, 120.0)] {
        let want = euler::euler_stress(e, s).expect("core accepts the input");
        let mut out = f64::NAN;
        let mut d = capi::Fault::detail(&capi::fault_of(
            &ricemath_stability::Error::NotConverged { steps: 3 },
            &[],
        ));
        // SAFETY: out and d are aligned, writable locals that do not overlap.
        let code = unsafe { capi::rm_stability_euler_stress(e, s, &raw mut out, &raw mut d) };
        assert_eq!(code, capi::RM_STABILITY_OK);
        assert_eq!(d.code, 0);
        assert_eq!(d.set, 0);
        assert_eq!(capi::rm_stability_error_kind(code), capi::RM_STABILITY_OK);
        assert_eq!(kind_name(code), kind_name(capi::RM_STABILITY_OK));
        assert_ne!(kind_name(code), kind_name(capi::RM_STABILITY_PANIC));
        assert_eq!(out.to_bits(), want.to_bits());
    }
}

#[test]
fn run_success_euler_slenderness_f32_writes_core_bits() {
    // Given valid f32 inputs and a null detail, when the f32 function runs, then the code is
    // 0 and the output has the bits of the core result (not the untouched start value).
    for (e, st) in [(2.0e11_f32, 2.5e8), (1.0, 1.0)] {
        let want = euler::euler_slenderness(e, st).expect("core accepts the input");
        let mut out = -3.0_f32;
        // SAFETY: out is an aligned, writable local; a null detail is allowed.
        let code =
            unsafe { capi::rm_stability_euler_slenderness_f32(e, st, &raw mut out, null_mut()) };
        assert_eq!(code, 0);
        assert_eq!(out.to_bits(), want.to_bits());
    }
}

#[test]
fn run_error_keeps_core_code_field_and_kind() {
    // Given a slenderness the core rejects, when the function runs, then the code is the core
    // error code with the input position, the kind is invalid input (not panic) and the field
    // is the core field name.
    let err = euler::euler_stress(2.0e11_f64, 0.0).expect_err("core rejects slenderness 0");
    let want = capi::error_code(&err, &["e", "slenderness", "out"]);
    let mut out = 4.25_f64;
    let mut d = capi::Fault::detail(&capi::fault_of(&err, &[]));
    d.code = -1;
    // SAFETY: out and d are aligned, writable locals that do not overlap.
    let code = unsafe { capi::rm_stability_euler_stress(2.0e11, 0.0, &raw mut out, &raw mut d) };
    assert_eq!(code, want);
    assert_eq!(d.code, want);
    assert_eq!(
        capi::rm_stability_error_kind(code),
        capi::RM_STABILITY_INVALID_INPUT
    );
    assert_eq!(code & 255, capi::RM_STABILITY_INVALID_INPUT);
    assert_eq!(kind_name(code), kind_name(capi::RM_STABILITY_INVALID_INPUT));
    let field: Vec<u8> = d
        .field
        .iter()
        .take_while(|b| **b != 0)
        .map(|b| b.to_ne_bytes()[0])
        .collect();
    assert_eq!(field, b"slenderness");
    assert_eq!(out.to_bits(), 4.25_f64.to_bits());
}
