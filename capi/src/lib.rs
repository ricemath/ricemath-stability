//! Stateless C interface to `ricemath-stability`.
//!
//! Each function returns 0 on success, else `kind + 256 * (k + 1)`. Outputs are written only after
//! every pointer is checked and the core succeeds. Returned strings are static.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::{CStr, c_char};
use ricemath_stability::{Error, Float, euler, johnson, secant};

// The core functions return errors and do not panic. A static library is the last Rust artifact of a
// firmware image, so it must hold the handler. Firmware links one Rust static library only.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// Success.
pub const RM_STABILITY_OK: i32 = 0;
/// An input is invalid (`Error::InvalidInput`).
pub const RM_STABILITY_INVALID_INPUT: i32 = 1;
/// The result is not finite in the type (`Error::NotFinite`).
pub const RM_STABILITY_NOT_FINITE: i32 = 2;
/// A root search did not converge (`Error::NotConverged`).
pub const RM_STABILITY_NOT_CONVERGED: i32 = 3;
/// An output pointer is null.
pub const RM_STABILITY_NULL_POINTER: i32 = 4;
/// The core panicked.
pub const RM_STABILITY_PANIC: i32 = 5;
/// An error variant this version does not know.
pub const RM_STABILITY_UNKNOWN_ERROR: i32 = 6;

const CORE_VERSION: &CStr = c"0.1.0";

/// The code of an error: `kind + 256 * (k + 1)`, `k` the position of the error's input name in
/// `inputs`; the kind alone when the error has no name or the name is not listed.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    let (kind, name) = match e {
        Error::InvalidInput { name, .. } => (RM_STABILITY_INVALID_INPUT, Some(*name)),
        Error::NotFinite => (RM_STABILITY_NOT_FINITE, None),
        Error::NotConverged { .. } => (RM_STABILITY_NOT_CONVERGED, None),
        _ => (RM_STABILITY_UNKNOWN_ERROR, None),
    };
    let pos = name.and_then(|n| inputs.iter().position(|i| *i == n));
    with_position(kind, pos)
}

fn with_position(kind: i32, pos: Option<usize>) -> i32 {
    match pos.and_then(|k| i32::try_from(k).ok()) {
        Some(k) => kind.saturating_add(256_i32.saturating_mul(k.saturating_add(1))),
        None => kind,
    }
}

#[cfg(feature = "std")]
fn run<T>(f: impl FnOnce() -> Result<T, Error>) -> Option<Result<T, Error>> {
    std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)).ok()
}

#[cfg(not(feature = "std"))]
fn run<T>(f: impl FnOnce() -> Result<T, Error>) -> Option<Result<T, Error>> {
    Some(f())
}

fn call<T: Float, const N: usize>(
    names: &[&str],
    outs: [*mut T; N],
    f: impl FnOnce() -> Result<[T; N], Error>,
) -> i32 {
    let first_out = names.len().saturating_sub(N);
    for (j, p) in outs.iter().enumerate() {
        if p.is_null() {
            return with_position(RM_STABILITY_NULL_POINTER, Some(first_out + j));
        }
    }
    match run(f) {
        None => RM_STABILITY_PANIC,
        Some(Ok(vals)) => {
            for (p, v) in outs.iter().zip(vals) {
                // SAFETY: the pointer is non-null and the caller promises it is aligned and writable.
                unsafe { p.write(v) };
            }
            RM_STABILITY_OK
        }
        Some(Err(e)) => error_code(&e, names),
    }
}

macro_rules! one {
    ($doc:literal, $n:ident, $t:ty, $core:path, [$($o:ident),+], $conv:expr, $($a:ident),+) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Each output must be null or aligned and writable for one value.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $n($($a: $t,)+ $($o: *mut $t),+) -> i32 {
            call(&[$(stringify!($a),)+ $(stringify!($o)),+], [$($o),+], || $core($($a),+).map($conv))
        }
    };
}

macro_rules! value {
    ($doc:literal, $n64:ident, $n32:ident, $core:path, $($a:ident),+) => {
        one!($doc, $n64, f64, $core, [out], |v| [v], $($a),+);
        one!($doc, $n32, f32, $core, [out], |v| [v], $($a),+);
    };
}

value!(
    "Euler critical load.",
    rm_stability_euler_load,
    rm_stability_euler_load_f32,
    euler::euler_load,
    e,
    i,
    l_eff
);
value!(
    "Euler critical stress.",
    rm_stability_euler_stress,
    rm_stability_euler_stress_f32,
    euler::euler_stress,
    e,
    slenderness
);
value!(
    "Slenderness at an Euler stress.",
    rm_stability_euler_slenderness,
    rm_stability_euler_slenderness_f32,
    euler::euler_slenderness,
    e,
    stress
);
value!(
    "Secant formula maximum stress.",
    rm_stability_secant_max_stress,
    rm_stability_secant_max_stress_f32,
    secant::secant_max_stress,
    sigma,
    e,
    slenderness,
    ecc
);
value!(
    "Mean stress at which the secant maximum reaches yield.",
    rm_stability_secant_yield_stress,
    rm_stability_secant_yield_stress_f32,
    secant::secant_yield_stress,
    yield_stress,
    e,
    slenderness,
    ecc
);
value!(
    "Johnson transition slenderness.",
    rm_stability_johnson_transition,
    rm_stability_johnson_transition_f32,
    johnson::johnson_transition,
    yield_stress,
    e
);
value!(
    "Johnson critical stress.",
    rm_stability_johnson_stress,
    rm_stability_johnson_stress_f32,
    johnson::johnson_stress,
    yield_stress,
    e,
    slenderness
);
value!(
    "Rankine critical stress.",
    rm_stability_rankine_stress,
    rm_stability_rankine_stress_f32,
    johnson::rankine_stress,
    yield_stress,
    e,
    slenderness
);

/// The kind of a code (`code & 255`).
#[unsafe(no_mangle)]
pub extern "C" fn rm_stability_error_kind(code: i32) -> i32 {
    code & 255
}

/// A static name of the kind of a code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_stability_error_kind_name(code: i32) -> *const c_char {
    match code & 255 {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"not_finite",
        3 => c"not_converged",
        4 => c"null_pointer",
        5 => c"panic",
        6 => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}

/// The static version string of the core.
#[unsafe(no_mangle)]
pub extern "C" fn rm_stability_version() -> *const c_char {
    CORE_VERSION.as_ptr()
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::ptr::null_mut;
    use ricemath_stability as c;

    fn s(p: *const c_char) -> &'static str {
        // SAFETY: the pointers come from static C strings of this crate.
        unsafe { CStr::from_ptr(p) }.to_str().unwrap_or("")
    }

    macro_rules! suite {
        ($m:ident, $t:ty, $sfx:literal, $load:ident, $sec:ident, $stress:ident) => {
            mod $m {
                use super::*;
                const MARK: $t = 7.5;

                #[test]
                fn bits() {
                    let mut o: $t = MARK;
                    // SAFETY: `o` is a valid writable value.
                    unsafe {
                        assert_eq!($load(200_000.0, 1e6, 3000.0, &raw mut o), 0);
                        assert_eq!(
                            o.to_bits(),
                            c::euler_load::<$t>(200_000.0, 1e6, 3000.0)
                                .unwrap()
                                .to_bits()
                        );
                        assert_eq!($stress(250.0, 200_000.0, 50.0, &raw mut o), 0);
                        assert_eq!(
                            o.to_bits(),
                            c::johnson_stress::<$t>(250.0, 200_000.0, 50.0)
                                .unwrap()
                                .to_bits()
                        );
                    }
                    let _ = $sec;
                }

                #[test]
                fn errors() {
                    let mut out: $t = MARK;
                    // SAFETY: `out` is a valid writable value.
                    unsafe {
                        assert_eq!($load(-1.0, 1e6, 3000.0, &raw mut out), 257);
                        assert_eq!($load(200_000.0, 1e6, <$t>::NAN, &raw mut out), 769);
                        assert_eq!($sec(300.0, 200_000.0, 100.0, 0.25, &raw mut out), 257);
                    }
                    assert_eq!(out, MARK);
                    // SAFETY: a null output is checked first.
                    assert_eq!(unsafe { $load(200_000.0, 1e6, 3000.0, null_mut()) }, 1028);
                }
            }
        };
    }

    suite!(
        f64s,
        f64,
        "",
        rm_stability_euler_load,
        rm_stability_secant_max_stress,
        rm_stability_johnson_stress
    );
    suite!(
        f32s,
        f32,
        "_f32",
        rm_stability_euler_load_f32,
        rm_stability_secant_max_stress_f32,
        rm_stability_johnson_stress_f32
    );

    #[test]
    fn rest_bits() {
        let mut o = 0.0_f64;
        // SAFETY: `o` is writable.
        unsafe {
            assert_eq!(rm_stability_euler_stress(200_000.0, 100.0, &raw mut o), 0);
            assert_eq!(
                o.to_bits(),
                c::euler_stress::<f64>(200_000.0, 100.0).unwrap().to_bits()
            );
            assert_eq!(
                rm_stability_euler_slenderness(200_000.0, 250.0, &raw mut o),
                0
            );
            assert_eq!(
                o.to_bits(),
                c::euler_slenderness::<f64>(200_000.0, 250.0)
                    .unwrap()
                    .to_bits()
            );
            assert_eq!(
                rm_stability_secant_yield_stress(250.0, 200_000.0, 100.0, 0.25, &raw mut o),
                0
            );
            assert_eq!(
                o.to_bits(),
                c::secant_yield_stress::<f64>(250.0, 200_000.0, 100.0, 0.25)
                    .unwrap()
                    .to_bits()
            );
            assert_eq!(
                rm_stability_johnson_transition(250.0, 200_000.0, &raw mut o),
                0
            );
            assert_eq!(
                o.to_bits(),
                c::johnson_transition::<f64>(250.0, 200_000.0)
                    .unwrap()
                    .to_bits()
            );
            assert_eq!(
                rm_stability_rankine_stress(250.0, 200_000.0, 100.0, &raw mut o),
                0
            );
            assert_eq!(
                o.to_bits(),
                c::rankine_stress::<f64>(250.0, 200_000.0, 100.0)
                    .unwrap()
                    .to_bits()
            );
        }
        let mut f = 0.0_f32;
        // SAFETY: `f` is writable.
        unsafe {
            assert_eq!(
                rm_stability_euler_stress_f32(200_000.0, 100.0, &raw mut f),
                0
            );
            assert_eq!(
                f.to_bits(),
                c::euler_stress::<f32>(200_000.0, 100.0).unwrap().to_bits()
            );
            assert_eq!(
                rm_stability_euler_slenderness_f32(200_000.0, 250.0, &raw mut f),
                0
            );
            assert_eq!(
                f.to_bits(),
                c::euler_slenderness::<f32>(200_000.0, 250.0)
                    .unwrap()
                    .to_bits()
            );
            assert_eq!(
                rm_stability_secant_yield_stress_f32(250.0, 200_000.0, 100.0, 0.25, &raw mut f),
                0
            );
            assert_eq!(
                f.to_bits(),
                c::secant_yield_stress::<f32>(250.0, 200_000.0, 100.0, 0.25)
                    .unwrap()
                    .to_bits()
            );
            assert_eq!(
                rm_stability_johnson_transition_f32(250.0, 200_000.0, &raw mut f),
                0
            );
            assert_eq!(
                f.to_bits(),
                c::johnson_transition::<f32>(250.0, 200_000.0)
                    .unwrap()
                    .to_bits()
            );
            assert_eq!(
                rm_stability_rankine_stress_f32(250.0, 200_000.0, 100.0, &raw mut f),
                0
            );
            assert_eq!(
                f.to_bits(),
                c::rankine_stress::<f32>(250.0, 200_000.0, 100.0)
                    .unwrap()
                    .to_bits()
            );
        }
    }

    #[test]
    fn f32_overflow() {
        assert_eq!(c::euler_load::<f32>(3e38, 1e10, 1.0), Err(Error::NotFinite));
        let mut f = 1.0_f32;
        // SAFETY: `f` is writable.
        assert_eq!(
            unsafe { rm_stability_euler_load_f32(3e38, 1e10, 1.0, &raw mut f) },
            2
        );
    }

    #[test]
    fn codes_and_names() {
        assert_eq!(error_code(&Error::NotConverged { steps: 5 }, &[]), 3);
        assert_eq!(
            error_code(
                &Error::InvalidInput {
                    name: "zz",
                    reason: "r"
                },
                &["e"]
            ),
            1
        );
        assert_eq!(rm_stability_error_kind(769), 1);
        let names = [
            "ok",
            "invalid_input",
            "not_finite",
            "not_converged",
            "null_pointer",
            "panic",
            "unknown_error",
        ];
        for (k, n) in names.iter().enumerate() {
            let code = i32::try_from(k).unwrap_or(0);
            assert_eq!(s(rm_stability_error_kind_name(code)), *n);
        }
        assert_eq!(s(rm_stability_error_kind_name(769)), "invalid_input");
        assert_eq!(s(rm_stability_error_kind_name(99)), "unknown");
        assert_eq!(s(rm_stability_version()), ricemath_stability::VERSION);
    }
}
