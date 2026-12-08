//! Check that `run` evaluates the core call for the C caller. Only a run with
//! `-p ricemath-stability-capi --no-default-features` compiles the `no_std` body of `run`.
use ricemath_stability::euler;
use ricemath_stability_capi as capi;

#[test]
fn run_gives_euler_core_result_and_core_error() {
    // Given valid inputs, when rm_stability_euler_load runs, then the code is 0 and the output
    // has the bits of the core result. A `None` from `run` gives the panic code instead.
    let want = euler::euler_load(2.0e11_f64, 8.0e-6, 3.0).expect("core accepts the input");
    let mut out = -1.0_f64;
    // SAFETY: out is an aligned, writable local and a null detail is allowed.
    let code = unsafe {
        capi::rm_stability_euler_load(2.0e11, 8.0e-6, 3.0, &raw mut out, core::ptr::null_mut())
    };
    assert_eq!(code, capi::RM_STABILITY_OK);
    assert_eq!(out.to_bits(), want.to_bits());

    // Given a length exactly at the rejected bound 0, when it runs, then the code is the core
    // error code, not the panic code, and the output is not written.
    let err = euler::euler_load(2.0e11_f64, 8.0e-6, 0.0).expect_err("core rejects length 0");
    let mut out = -1.0_f64;
    // SAFETY: out is an aligned, writable local and a null detail is allowed.
    let code = unsafe {
        capi::rm_stability_euler_load(2.0e11, 8.0e-6, 0.0, &raw mut out, core::ptr::null_mut())
    };
    assert_eq!(code, capi::error_code(&err, &["e", "i", "l_eff", "out"]));
    assert_eq!(
        capi::rm_stability_error_kind(code),
        capi::RM_STABILITY_INVALID_INPUT
    );
    assert_eq!(out.to_bits(), (-1.0_f64).to_bits());
}
