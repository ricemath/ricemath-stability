//! Check that the internal `run` wrapper passes the core result through, in std and `no_std` builds.
use core::ptr::null_mut;
use ricemath_stability::euler;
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

fn assert_clear(d: &capi::RmStabilityErrorDetail) {
    assert_eq!(d.code, 0);
    assert_eq!(d.set, 0);
    assert_eq!((d.expected, d.found, d.index), (0, 0, 0));
    assert_eq!(d.expected_value.to_bits(), 0);
    assert_eq!(d.found_value.to_bits(), 0);
    assert!(d.field.iter().all(|b| *b == 0));
    assert!(d.reason.iter().all(|b| *b == 0));
}

#[test]
fn run_passes_core_success_f64() {
    // Given valid inputs, when the exported function runs, then the code is 0 (not the
    // panic code 5 of a `None` run), the detail is clear and the output has the core bits.
    for (e, i, l) in [
        (2.0e11, 8.0e-6, 3.0),
        (1.0, 1.0, 1.0),
        (7.0e10, 1.0e-9, 0.25),
    ] {
        let want = euler::euler_load(e, i, l).expect("core accepts the input");
        let mut out = f64::NAN;
        let mut d = dirty_detail();
        // SAFETY: out and d are aligned, writable locals that do not overlap.
        let code = unsafe { capi::rm_stability_euler_load(e, i, l, &raw mut out, &raw mut d) };
        assert_eq!(code, 0);
        assert_eq!(capi::rm_stability_error_kind(code), 0);
        assert_clear(&d);
        assert_eq!(out.to_bits(), want.to_bits());
        assert_ne!(out.to_bits(), 0.0_f64.to_bits());
    }
}

#[test]
fn run_passes_core_success_f32() {
    // Given valid f32 inputs, when the exported function runs with a null detail, then the
    // code is 0 and the output has the exact core bits.
    for (e, i, l) in [(2.0e11_f32, 8.0e-6, 3.0), (1.0, 1.0, 1.0)] {
        let want = euler::euler_load(e, i, l).expect("core accepts the input");
        let mut out = f32::NAN;
        // SAFETY: out is an aligned, writable local; a null detail is allowed.
        let code = unsafe { capi::rm_stability_euler_load_f32(e, i, l, &raw mut out, null_mut()) };
        assert_eq!(code, 0);
        assert_eq!(out.to_bits(), want.to_bits());
    }
}

#[test]
fn run_passes_core_error_not_panic() {
    // Given an input the core rejects, when the exported function runs, then the code is the
    // core error code with position (not panic code 5) and the output is not written.
    let err = euler::euler_load(-1.0_f64, 1.0, 1.0).expect_err("core rejects e < 0");
    let want = capi::error_code(&err, &["e", "i", "l_eff", "out"]);
    let mut out = 9.5_f64;
    let mut d = dirty_detail();
    // SAFETY: out and d are aligned, writable locals that do not overlap.
    let code = unsafe { capi::rm_stability_euler_load(-1.0, 1.0, 1.0, &raw mut out, &raw mut d) };
    assert_eq!(code, want);
    assert_eq!(d.code, want);
    assert_ne!(
        capi::rm_stability_error_kind(code),
        capi::RM_STABILITY_PANIC
    );
    assert_eq!(out.to_bits(), 9.5_f64.to_bits());
}
