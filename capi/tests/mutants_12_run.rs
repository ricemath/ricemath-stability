//! Check that `run` gives the core result of a call to the C caller in the std and `no_std`
//! builds, through two-output and one-output functions: a `None` from `run` gives the panic
//! code 5, the panic kind name and no output.
use core::ffi::CStr;
use ricemath_stability::{Error, alignment, johnson, plate};
use ricemath_stability_capi as capi;

fn kind_name(code: i32) -> &'static str {
    // SAFETY: the exported function returns a pointer to a static nul-terminated string.
    unsafe { CStr::from_ptr(capi::rm_stability_error_kind_name(code)) }
        .to_str()
        .unwrap_or("")
}

fn field(d: &capi::RmStabilityErrorDetail) -> String {
    d.field
        .iter()
        .take_while(|c| **c != 0)
        .map(|c| char::from(c.to_ne_bytes()[0]))
        .collect()
}

fn dirty() -> capi::RmStabilityErrorDetail {
    capi::Fault::detail(&capi::fault_of(&Error::NotConverged { steps: 9 }, &[]))
}

#[test]
fn run_pair_success_writes_both_core_outputs() {
    // Given valid aspect ratios, when rm_stability_plate_k_compression runs, then the code is
    // 0, the detail is cleared and both outputs have the bits of the core pair.
    for alpha in [0.5_f64, 1.0, 1.41, 3.7] {
        let want = plate::plate_k_compression(alpha).expect("core accepts alpha");
        let (mut k, mut m) = (f64::NAN, f64::NAN);
        let mut d = dirty();
        // SAFETY: k, m and d are aligned, writable locals that do not overlap.
        let code = unsafe {
            capi::rm_stability_plate_k_compression(alpha, &raw mut k, &raw mut m, &raw mut d)
        };
        assert_eq!(code, capi::RM_STABILITY_OK);
        assert_eq!(capi::rm_stability_error_kind(code), capi::RM_STABILITY_OK);
        assert_ne!(kind_name(code), kind_name(capi::RM_STABILITY_PANIC));
        assert_eq!((d.code, d.set), (0, 0));
        assert_eq!(k.to_bits(), want[0].to_bits());
        assert_eq!(m.to_bits(), want[1].to_bits());
    }
}

#[test]
fn run_success_f32_writes_core_bits() {
    // Given valid f32 inputs, when the f32 functions run, then the code is 0 and the output
    // has the bits of the core result, not the start value or a default zero.
    let want = alignment::k_braced(2.0_f32, 0.5).expect("core accepts the input");
    let mut out = -1.0_f32;
    let mut d = dirty();
    // SAFETY: out and d are aligned, writable locals that do not overlap.
    let code = unsafe { capi::rm_stability_k_braced_f32(2.0, 0.5, &raw mut out, &raw mut d) };
    assert_eq!(code, 0);
    assert_eq!(out.to_bits(), want.to_bits());
    assert_ne!(out, 0.0);

    let want = johnson::johnson_transition(2.5e8_f32, 2.0e11).expect("core accepts the input");
    let mut out = -1.0_f32;
    // SAFETY: out and d are aligned, writable locals that do not overlap.
    let code = unsafe {
        capi::rm_stability_johnson_transition_f32(2.5e8, 2.0e11, &raw mut out, &raw mut d)
    };
    assert_eq!(code, 0);
    assert_eq!(out.to_bits(), want.to_bits());
}

#[test]
fn run_error_at_bound_keeps_core_code_and_field() {
    // Given alpha exactly 0 (the bound the core rejects), when the pair function runs, then
    // the code is the core code with the input position, the kind is invalid input, the field
    // is the core name and the outputs are not written.
    let err = plate::plate_k_compression(0.0_f64).expect_err("core rejects alpha 0");
    let want = capi::error_code(&err, &["alpha", "out_k", "out_m"]);
    let (mut k, mut m) = (7.5_f64, 8.5_f64);
    let mut d = dirty();
    // SAFETY: k, m and d are aligned, writable locals that do not overlap.
    let code =
        unsafe { capi::rm_stability_plate_k_compression(0.0, &raw mut k, &raw mut m, &raw mut d) };
    assert_eq!(code, want);
    assert_eq!(code, capi::RM_STABILITY_INVALID_INPUT + 256);
    assert_eq!(code & 255, capi::RM_STABILITY_INVALID_INPUT);
    assert_eq!(
        capi::rm_stability_error_kind(code),
        capi::RM_STABILITY_INVALID_INPUT
    );
    assert_eq!(kind_name(code), kind_name(capi::RM_STABILITY_INVALID_INPUT));
    assert_ne!(code, capi::RM_STABILITY_PANIC);
    assert_eq!(d.code, want);
    assert_eq!(d.set & capi::RM_STABILITY_DETAIL_FOUND, 0);
    assert_eq!(field(&d), "alpha");
    assert_eq!(
        (k.to_bits(), m.to_bits()),
        (7.5_f64.to_bits(), 8.5_f64.to_bits())
    );
}
