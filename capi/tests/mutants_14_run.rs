//! Check that the exported calls give the core result, and a null output pointer gives its code.
use ricemath_stability::euler;
use ricemath_stability_capi as capi;

#[test]
fn euler_load_matches_core_bits_and_error_detail() {
    // Given valid inputs, when the call runs, then the code is 0 and the bits are the core bits.
    let want = euler::euler_load(1.5e11_f64, 2.0e-6, 2.5).expect("core accepts the input");
    let mut out = -1.0_f64;
    let mut detail = core::mem::MaybeUninit::<capi::RmStabilityErrorDetail>::zeroed();
    // SAFETY: out and detail are aligned, writable locals.
    let code = unsafe {
        capi::rm_stability_euler_load(1.5e11, 2.0e-6, 2.5, &raw mut out, detail.as_mut_ptr())
    };
    assert_eq!(code, capi::RM_STABILITY_OK);
    assert_eq!(out.to_bits(), want.to_bits());
    // SAFETY: the call wrote the whole detail.
    assert_eq!(unsafe { detail.assume_init() }.code, 0);

    // Given a null output pointer, when the call runs, then the code is the null-pointer kind.
    // SAFETY: a null output is allowed and reported; a null detail is allowed.
    let code = unsafe {
        capi::rm_stability_euler_load(
            1.5e11,
            2.0e-6,
            2.5,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(
        capi::rm_stability_error_kind(code),
        capi::RM_STABILITY_NULL_POINTER
    );
}
