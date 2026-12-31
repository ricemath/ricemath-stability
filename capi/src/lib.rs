//! Stateless C interface to `ricemath-stability`.
//!
//! Each function returns 0 on success, else `kind + 256 * (k + 1)`. Outputs are written only after
//! every pointer is checked and the core succeeds. Returned strings are static.
#![cfg_attr(not(feature = "std"), no_std)]

// Host static and dynamic libraries need a panic runtime even with the std feature disabled.
// Firmware uses the handler below and never links std.
#[cfg(all(not(feature = "std"), not(target_os = "none")))]
extern crate std;

#[rustfmt::skip]
mod forms;
pub mod measured;
pub mod propagate;
use core::ffi::{CStr, c_char};
pub use forms::*;
use ricemath_stability::{
    Error, Float, alignment, beamcolumn, euler, johnson, ltb, plate, secant, torsional,
};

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

/// `expected` is valid.
pub const RM_STABILITY_DETAIL_EXPECTED: u32 = 1;
/// `found` is valid.
pub const RM_STABILITY_DETAIL_FOUND: u32 = 2;
/// `index` is valid.
pub const RM_STABILITY_DETAIL_INDEX: u32 = 4;
/// `expected_value` is valid.
pub const RM_STABILITY_DETAIL_EXPECTED_VALUE: u32 = 8;
/// `found_value` is valid.
pub const RM_STABILITY_DETAIL_FOUND_VALUE: u32 = 16;

/// Caller-owned error information, shared by f64 and f32 calls.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmStabilityErrorDetail {
    /// Status code returned by the call.
    pub code: i32,
    /// Bits marking which numeric fields are valid; all others are zero.
    pub set: u32,
    /// Expected count, when its bit is set.
    pub expected: u64,
    /// Observed count or convergence steps, when its bit is set.
    pub found: u64,
    /// Related index, when its bit is set.
    pub index: u64,
    /// Expected value, when its bit is set.
    pub expected_value: f64,
    /// Observed value, when its bit is set.
    pub found_value: f64,
    /// Core input name as UTF-8, terminated and padded with zeros.
    pub field: [c_char; 32],
    /// Core reason as UTF-8, terminated and padded with zeros.
    pub reason: [c_char; 128],
}

const EMPTY_DETAIL: RmStabilityErrorDetail = RmStabilityErrorDetail {
    code: 0,
    set: 0,
    expected: 0,
    found: 0,
    index: 0,
    expected_value: 0.0,
    found_value: 0.0,
    field: [0; 32],
    reason: [0; 128],
};

/// Compact error description used before writing the caller's detail.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
    found: Option<u64>,
}

impl Fault {
    /// Build the complete detail, with unused numbers and trailing bytes zeroed.
    #[must_use]
    pub fn detail(&self) -> RmStabilityErrorDetail {
        let mut d = RmStabilityErrorDetail {
            code: self.code,
            ..EMPTY_DETAIL
        };
        if let Some(found) = self.found {
            d.set = RM_STABILITY_DETAIL_FOUND;
            d.found = found;
        }
        copy_text(&mut d.field, self.field);
        copy_text(&mut d.reason, self.reason);
        d
    }
}

fn copy_text<const N: usize>(out: &mut [c_char; N], text: &str) {
    out.fill(0);
    let mut end = text.len().min(N.saturating_sub(1));
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    for (dst, src) in out.iter_mut().zip(text.bytes().take(end)) {
        *dst = c_char::from_ne_bytes([src]);
    }
}

/// Map a core error while preserving its core field name and reason.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let mut fault = Fault {
        code: error_code(e, inputs),
        field: "",
        reason: "",
        found: None,
    };
    match e {
        Error::InvalidInput { name, reason } => {
            fault.field = name;
            fault.reason = reason;
        }
        Error::NotConverged { steps } => fault.found = Some(u64::from(*steps)),
        _ => {}
    }
    fault
}

const CORE_VERSION: &CStr = c"0.1.2";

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
    names: &[&'static str],
    outs: [*mut T; N],
    f: impl FnOnce() -> Result<[T; N], Error>,
) -> Result<(), Fault> {
    let first_out = names.len().saturating_sub(N);
    for (j, p) in outs.iter().enumerate() {
        if p.is_null() {
            return Err(Fault {
                code: with_position(RM_STABILITY_NULL_POINTER, Some(first_out + j)),
                field: names.get(first_out + j).copied().unwrap_or(""),
                reason: "the pointer is null",
                found: None,
            });
        }
    }
    match run(f) {
        None => Err(Fault {
            code: RM_STABILITY_PANIC,
            field: "",
            reason: "the library had an internal error",
            found: None,
        }),
        Some(Ok(vals)) => {
            for (p, v) in outs.iter().zip(vals) {
                // SAFETY: the pointer is non-null and the caller promises it is aligned and writable.
                unsafe { p.write(v) };
            }
            Ok(())
        }
        Some(Err(e)) => Err(fault_of(&e, names)),
    }
}

fn finish(result: Result<(), Fault>, detail: *mut RmStabilityErrorDetail) -> i32 {
    let d = match result {
        Ok(()) => EMPTY_DETAIL,
        Err(fault) => fault.detail(),
    };
    if !detail.is_null() {
        // SAFETY: the C caller promises detail is aligned, writable and does not overlap arguments.
        unsafe { detail.write(d) };
    }
    d.code
}

macro_rules! one {
    ($doc:literal, $n:ident, $t:ty, $core:path, [$($o:ident),+], $conv:expr, $($a:ident),+) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Each output must be null or aligned and writable for one value.
        /// `detail` is null, or aligned and valid for a write of one struct, and it does not
        /// overlap another argument. The library does not check overlap.
        /// A thread or task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $n($($a: $t,)+ $($o: *mut $t,)+ detail: *mut RmStabilityErrorDetail) -> i32 {
            let result = call(&[$(stringify!($a),)+ $(stringify!($o)),+], [$($o),+], || $core($($a),+).map($conv));
            finish(result, detail)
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

macro_rules! pair {
    ($doc:literal, $n64:ident, $n32:ident, $core:path, $($a:ident),+) => {
        one!($doc, $n64, f64, $core, [out_k, out_m], |v| v, $($a),+);
        one!($doc, $n32, f32, $core, [out_k, out_m], |v| v, $($a),+);
    };
}

value!(
    "Braced-frame effective length factor; inputs and result are dimensionless.",
    rm_stability_k_braced,
    rm_stability_k_braced_f32,
    alignment::k_braced,
    ga,
    gb
);
value!(
    "Sway-frame effective length factor; inputs and result are dimensionless.",
    rm_stability_k_sway,
    rm_stability_k_sway_f32,
    alignment::k_sway,
    ga,
    gb
);
value!(
    "Torsional buckling load in force units; use one consistent unit system.",
    rm_stability_torsional_load,
    rm_stability_torsional_load_f32,
    torsional::torsional_load,
    e,
    g,
    j,
    cw,
    l_z,
    r0
);
value!(
    "Symmetric flexural-torsional load in the input force units; h is dimensionless.",
    rm_stability_flexural_torsional_symmetric,
    rm_stability_flexural_torsional_symmetric_f32,
    torsional::flexural_torsional_symmetric,
    py,
    pz,
    h
);
value!(
    "Flexural-torsional buckling load in force units; use consistent force and length units.",
    rm_stability_flexural_torsional_load,
    rm_stability_flexural_torsional_load_f32,
    torsional::flexural_torsional_load,
    px,
    py,
    pz,
    x0,
    y0,
    r0
);
value!(
    "Lateral-torsional critical moment in force times length; use one consistent unit system.",
    rm_stability_ltb_moment,
    rm_stability_ltb_moment_f32,
    ltb::ltb_moment,
    e,
    g,
    iy,
    j,
    cw,
    l,
    k,
    kw
);
value!(
    "Lateral-torsional critical span in length units; use one consistent unit system.",
    rm_stability_ltb_length,
    rm_stability_ltb_length_f32,
    ltb::ltb_length,
    e,
    g,
    iy,
    j,
    cw,
    m
);
pair!(
    "Dimensionless plate coefficient k and half-wave count m as a float; alpha is dimensionless.",
    rm_stability_plate_k_compression,
    rm_stability_plate_k_compression_f32,
    plate::plate_k_compression,
    alpha
);
pair!(
    "Dimensionless biaxial plate coefficient k and half-wave count m as a float; inputs are dimensionless.",
    rm_stability_plate_k_biaxial,
    rm_stability_plate_k_biaxial_f32,
    plate::plate_k_biaxial,
    alpha,
    phi
);
value!(
    "Critical plate stress in the units of e; use one consistent unit system.",
    rm_stability_plate_critical_stress,
    rm_stability_plate_critical_stress_f32,
    plate::plate_critical_stress,
    k,
    e,
    nu,
    t,
    b
);
value!(
    "Uniform-load moment amplification; input and result are dimensionless, angles in radians.",
    rm_stability_amplification_uniform_load,
    rm_stability_amplification_uniform_load_f32,
    beamcolumn::amplification_uniform_load,
    p
);
value!(
    "Point-load moment amplification; input and result are dimensionless, angles in radians.",
    rm_stability_amplification_point_load,
    rm_stability_amplification_point_load_f32,
    beamcolumn::amplification_point_load,
    p
);
value!(
    "End-moment amplification; inputs and result are dimensionless, angles in radians.",
    rm_stability_amplification_end_moments,
    rm_stability_amplification_end_moments_f32,
    beamcolumn::amplification_end_moments,
    p,
    beta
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
        7 => c"jump",
        _ => c"unknown",
    }
    .as_ptr()
}

/// A static text for a measured-output note: 0 none, kind + 256 * (input position + 1).
#[unsafe(no_mangle)]
pub extern "C" fn rm_stability_note_text(note: i32) -> *const c_char {
    let named = note >> 8 > 0;
    match (note & 255, note >= 0, named) {
        (0, true, false) => c"no report",
        (1, true, false) => c"near_limit",
        (1, true, true) => c"near_limit at a named input",
        (2, true, false) => c"unavailable",
        (2, true, true) => c"unavailable at a named input",
        _ => c"unknown note",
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

    #[test]
    fn run_evaluates_once_and_preserves_nondefault_results() {
        #[derive(Debug, PartialEq)]
        struct NonDefault(u32);

        // Given a closure with observable work and a result without Default, when run
        // returns, then it has evaluated that closure exactly once and kept its value.
        let calls = core::cell::Cell::new(0);
        let result = run(|| {
            calls.set(calls.get() + 1);
            Ok(NonDefault(37))
        });
        assert_eq!(calls.get(), 1);
        assert_eq!(result, Some(Ok(NonDefault(37))));

        // Given an error, when run returns, then it preserves the full error payload.
        let error = Error::NotConverged { steps: 17 };
        let result = run::<NonDefault>(|| {
            calls.set(calls.get() + 1);
            Err(error)
        });
        assert_eq!(calls.get(), 2);
        assert_eq!(result, Some(Err(error)));
    }

    fn s(p: *const c_char) -> &'static str {
        // SAFETY: the pointers come from static C strings of this crate.
        unsafe { CStr::from_ptr(p) }.to_str().unwrap_or("")
    }

    fn dirty_detail() -> RmStabilityErrorDetail {
        RmStabilityErrorDetail {
            code: -1,
            set: u32::MAX,
            expected: 9,
            found: 9,
            index: 9,
            expected_value: 9.0,
            found_value: 9.0,
            field: [1; 32],
            reason: [1; 128],
        }
    }

    fn assert_text<const N: usize>(text: &[c_char; N], expected: &str) {
        let bytes = text.map(|b| u8::from_ne_bytes(b.to_ne_bytes()));
        let end = bytes.iter().position(|b| *b == 0).unwrap_or(N);
        assert_eq!(
            core::str::from_utf8(bytes.get(..end).unwrap_or(&[])),
            Ok(expected)
        );
        assert!(bytes.iter().skip(end).all(|b| *b == 0));
        assert!(end < N);
    }

    fn assert_detail(d: &RmStabilityErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(d.code, code);
        assert_eq!(d.set, 0);
        assert_eq!((d.expected, d.found, d.index), (0, 0, 0));
        assert_eq!(d.expected_value.to_bits(), 0);
        assert_eq!(d.found_value.to_bits(), 0);
        assert_text(&d.field, field);
        assert_text(&d.reason, reason);
    }

    macro_rules! detail_case {
        ($f:ident, $code:expr, $field:expr, $reason:expr, $($a:expr),+) => {{
            let mut d = dirty_detail();
            // SAFETY: all outputs and detail are separate writable values or null.
            assert_eq!(unsafe { $f($($a,)+ &raw mut d) }, $code);
            assert_detail(&d, $code, $field, $reason);
            // SAFETY: outputs are writable or null; null detail is permitted.
            assert_eq!(unsafe { $f($($a,)+ null_mut()) }, $code);
        }};
    }

    #[test]
    fn copy_text_short_buffers_and_utf8_boundary() {
        let mut empty = [];
        copy_text(&mut empty, "é");
        assert_eq!(empty, []);
        let mut one = [1; 1];
        copy_text(&mut one, "é");
        assert_eq!(one, [0]);
        let mut short = [1; 2];
        copy_text(&mut short, "ab");
        assert_eq!(short, [97, 0]);
        copy_text(&mut short, "é");
        assert_eq!(short, [0, 0]);
        let mut exact = [1; 3];
        copy_text(&mut exact, "é");
        assert_eq!(
            exact.map(|b| u8::from_ne_bytes(b.to_ne_bytes())),
            [195, 169, 0]
        );
        copy_text(&mut exact, "aé");
        assert_eq!(exact, [97, 0, 0]);
    }

    #[test]
    fn detail_layout() {
        use core::mem::{offset_of, size_of};
        assert_eq!(size_of::<RmStabilityErrorDetail>(), 208);
        assert_eq!(offset_of!(RmStabilityErrorDetail, code), 0);
        assert_eq!(offset_of!(RmStabilityErrorDetail, set), 4);
        assert_eq!(offset_of!(RmStabilityErrorDetail, expected), 8);
        assert_eq!(offset_of!(RmStabilityErrorDetail, found), 16);
        assert_eq!(offset_of!(RmStabilityErrorDetail, index), 24);
        assert_eq!(offset_of!(RmStabilityErrorDetail, expected_value), 32);
        assert_eq!(offset_of!(RmStabilityErrorDetail, found_value), 40);
        assert_eq!(offset_of!(RmStabilityErrorDetail, field), 48);
        assert_eq!(offset_of!(RmStabilityErrorDetail, reason), 80);
    }

    #[test]
    fn faults_and_utf8() {
        for steps in [0, 5] {
            let d = fault_of(&Error::NotConverged { steps }, &[]).detail();
            assert_eq!(d.code, 3);
            assert_eq!(d.set, RM_STABILITY_DETAIL_FOUND);
            assert_eq!(d.found, u64::from(steps));
            assert_eq!((d.expected, d.index), (0, 0));
            assert_eq!(d.expected_value.to_bits(), 0);
            assert_eq!(d.found_value.to_bits(), 0);
            assert_text(&d.field, "");
            assert_text(&d.reason, "");
        }
        let d = fault_of(
            &Error::InvalidInput {
                name: "x0",
                reason: "r",
            },
            &["e"],
        )
        .detail();
        assert_detail(&d, 1, "x0", "r");
        for text in [
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaé",
        ] {
            let fault = Fault {
                code: 1,
                field: text,
                reason: text,
                found: None,
            };
            let d = fault.detail();
            assert_text(&d.reason, text);
            let end = if text.ends_with('é') { 30 } else { 31 };
            assert_text(&d.field, text.get(..end).unwrap_or(""));
        }
        let bytes = [b'a'; 128];
        let text = core::str::from_utf8(&bytes).unwrap();
        let mut reason = [1; 128];
        copy_text(&mut reason, text);
        assert_text(&reason, text.get(..127).unwrap_or(""));
        assert_eq!(RM_STABILITY_DETAIL_EXPECTED, 1);
        assert_eq!(RM_STABILITY_DETAIL_INDEX, 4);
        assert_eq!(RM_STABILITY_DETAIL_EXPECTED_VALUE, 8);
        assert_eq!(RM_STABILITY_DETAIL_FOUND_VALUE, 16);
    }

    #[cfg(feature = "std")]
    #[test]
    fn panic_detail() {
        let mut out = 7.5_f64;
        let result = call(&["out"], [&raw mut out], || {
            std::panic::resume_unwind(Box::new(()));
        });
        let mut d = dirty_detail();
        assert_eq!(finish(result, &raw mut d), 5);
        assert_detail(&d, 5, "", "the library had an internal error");
        assert_eq!(out.to_bits(), 7.5_f64.to_bits());
    }

    macro_rules! suite {
        ($m:ident, $t:ty, $sfx:literal, $load:ident, $sec:ident, $stress:ident) => {
            mod $m {
                use super::*;
                const MARK: $t = 7.5;

                fn failed_call(case: usize) {
                    let mut out: $t = MARK;
                    match case {
                        0 => detail_case!(
                            $load,
                            257,
                            "e",
                            "must be finite and greater than 0",
                            -1.0,
                            1e6,
                            3000.0,
                            &raw mut out
                        ),
                        1 => detail_case!(
                            $load,
                            769,
                            "l_eff",
                            "must be finite",
                            200_000.0,
                            1e6,
                            <$t>::NAN,
                            &raw mut out
                        ),
                        2 => detail_case!(
                            $sec,
                            257,
                            "sigma",
                            "must be less than the Euler stress",
                            300.0,
                            200_000.0,
                            100.0,
                            0.25,
                            &raw mut out
                        ),
                        _ => detail_case!(
                            $load,
                            1028,
                            "out",
                            "the pointer is null",
                            200_000.0,
                            1e6,
                            3000.0,
                            null_mut()
                        ),
                    }
                    assert_eq!(out.to_bits(), MARK.to_bits());
                }

                #[test]
                fn details_and_success_reset() {
                    for case in 0..4 {
                        failed_call(case);
                    }
                    let mut d = dirty_detail();
                    let mut out: $t = MARK;
                    // SAFETY: output and detail are separate writable values.
                    let code = unsafe { $load(-1.0, 1e6, 3000.0, &raw mut out, &raw mut d) };
                    assert_detail(&d, code, "e", "must be finite and greater than 0");
                    assert_eq!(
                        // SAFETY: output and detail are separate writable values.
                        unsafe { $load(200_000.0, 1e6, 3000.0, &raw mut out, &raw mut d) },
                        0
                    );
                    assert_detail(&d, 0, "", "");
                }

                #[cfg(feature = "std")]
                #[test]
                fn independent_threads() {
                    std::thread::scope(|scope| {
                        for case in 0..4 {
                            scope.spawn(move || failed_call(case));
                        }
                    });
                }

                #[test]
                fn bits() {
                    let mut o: $t = MARK;
                    // SAFETY: `o` is a valid writable value; null detail is permitted.
                    let code = unsafe { $load(200_000.0, 1e6, 3000.0, &raw mut o, null_mut()) };
                    assert_eq!(code, 0);
                    assert_eq!(
                        o.to_bits(),
                        c::euler_load::<$t>(200_000.0, 1e6, 3000.0)
                            .unwrap()
                            .to_bits()
                    );
                    // SAFETY: `o` is a valid writable value; null detail is permitted.
                    let code = unsafe { $stress(250.0, 200_000.0, 50.0, &raw mut o, null_mut()) };
                    assert_eq!(code, 0);
                    assert_eq!(
                        o.to_bits(),
                        c::johnson_stress::<$t>(250.0, 200_000.0, 50.0)
                            .unwrap()
                            .to_bits()
                    );
                    let _ = $sec;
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

    macro_rules! chk {
        ($f:ident, $core:expr, $($x:expr),+) => {{
            let mut o = 0.0;
            // SAFETY: `o` is a valid writable value.
            let r = unsafe { $f($($x,)+ &raw mut o, null_mut()) };
            assert_eq!(r, 0);
            assert_eq!(o.to_bits(), $core.unwrap().to_bits());
        }};
    }

    #[test]
    fn rest_bits_f64() {
        chk!(
            rm_stability_euler_stress,
            c::euler_stress::<f64>(200_000.0, 100.0),
            200_000.0,
            100.0
        );
        chk!(
            rm_stability_euler_slenderness,
            c::euler_slenderness::<f64>(200_000.0, 250.0),
            200_000.0,
            250.0
        );
        chk!(
            rm_stability_secant_yield_stress,
            c::secant_yield_stress::<f64>(250.0, 200_000.0, 100.0, 0.25),
            250.0,
            200_000.0,
            100.0,
            0.25
        );
        chk!(
            rm_stability_johnson_transition,
            c::johnson_transition::<f64>(250.0, 200_000.0),
            250.0,
            200_000.0
        );
        chk!(
            rm_stability_rankine_stress,
            c::rankine_stress::<f64>(250.0, 200_000.0, 100.0),
            250.0,
            200_000.0,
            100.0
        );
    }

    #[test]
    fn rest_bits_f32() {
        chk!(
            rm_stability_euler_stress_f32,
            c::euler_stress::<f32>(200_000.0, 100.0),
            200_000.0,
            100.0
        );
        chk!(
            rm_stability_euler_slenderness_f32,
            c::euler_slenderness::<f32>(200_000.0, 250.0),
            200_000.0,
            250.0
        );
        chk!(
            rm_stability_secant_yield_stress_f32,
            c::secant_yield_stress::<f32>(250.0, 200_000.0, 100.0, 0.25),
            250.0,
            200_000.0,
            100.0,
            0.25
        );
        chk!(
            rm_stability_johnson_transition_f32,
            c::johnson_transition::<f32>(250.0, 200_000.0),
            250.0,
            200_000.0
        );
        chk!(
            rm_stability_rankine_stress_f32,
            c::rankine_stress::<f32>(250.0, 200_000.0, 100.0),
            250.0,
            200_000.0,
            100.0
        );
    }

    #[test]
    fn f32_overflow() {
        assert_eq!(c::euler_load::<f32>(3e38, 1e10, 1.0), Err(Error::NotFinite));
        let mut f = 1.0_f32;
        // SAFETY: `f` is writable.
        let r = unsafe { rm_stability_euler_load_f32(3e38, 1e10, 1.0, &raw mut f, null_mut()) };
        assert_eq!(r, 2);
        detail_case!(
            rm_stability_euler_load_f32,
            2,
            "",
            "",
            3e38,
            1e10,
            1.0,
            &raw mut f
        );
        assert_eq!(f.to_bits(), 1.0_f32.to_bits());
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
    macro_rules! export_tests {
        ($( $kind:ident $core:ident: $f64:ident, $f32:ident ($($a:expr),+); )+) => {
            mod exports_f64 {
                use super::*;
                $(use super::$f64 as $core;)+
                export_tests!(@suite f64; $( $kind $core ($($a),+); )+);
            }
            mod exports_f32 {
                use super::*;
                $(use super::$f32 as $core;)+
                export_tests!(@suite f32; $( $kind $core ($($a),+); )+);
            }
        };
        (@value $t:ty, $core:ident ($($a:expr),+)) => {{
            let expected = c::$core::<$t>($($a),+);
            assert!(expected.is_ok());
            let mut out: $t = 7.5;
            // SAFETY: out is writable and null detail is permitted.
            assert_eq!(unsafe { $core($($a,)+ &raw mut out, null_mut()) }, 0);
            assert_eq!(out.to_bits(), expected.unwrap().to_bits());
        }};
        (@pair $t:ty, $core:ident ($($a:expr),+)) => {{
            let expected = c::$core::<$t>($($a),+);
            assert!(expected.is_ok());
            let [mut k, mut m]: [$t; 2] = [7.5, 7.5];
            // SAFETY: both outputs are separate writable values; null detail is permitted.
            assert_eq!(unsafe { $core($($a,)+ &raw mut k, &raw mut m, null_mut()) }, 0);
            let [ek, em] = expected.unwrap();
            assert_eq!([k.to_bits(), m.to_bits()], [ek.to_bits(), em.to_bits()]);
        }};
        (@suite $t:ty; $( $kind:ident $core:ident ($($a:expr),+); )+) => {
            #[test]
            fn all_exports_match_core_bits() {
                $(export_tests!(@$kind $t, $core ($($a),+));)+
                export_tests!(@value $t, k_sway (0.5, 10.0));
            }

            #[test]
            fn invalid_calls_preserve_outputs_and_details() {
                const MARK: $t = 7.5;
                const M_MARK: $t = 8.5;
                let mut out: $t = MARK;
                let mut m: $t = M_MARK;
                detail_case!(flexural_torsional_symmetric, 769, "h", "must be at most 1",
                    3.0, 2.0, 2.0, &raw mut out);
                assert_eq!(out.to_bits(), MARK.to_bits());
                detail_case!(plate_k_biaxial, 513, "phi", "must be finite and at most 2",
                    1.5, 3.0, &raw mut out, &raw mut m);
                assert_eq!(out.to_bits(), MARK.to_bits());
                assert_eq!(m.to_bits(), M_MARK.to_bits());
                detail_case!(plate_k_compression, 772, "out_m", "the pointer is null",
                    1.5, &raw mut out, null_mut());
                assert_eq!(out.to_bits(), MARK.to_bits());
                // SAFETY: out is writable and null detail is permitted.
                assert_eq!(unsafe { amplification_end_moments(0.5, 2.0, &raw mut out, null_mut()) }, 513);
                assert_eq!(out.to_bits(), MARK.to_bits());
                // SAFETY: out is writable and null detail is permitted.
                assert_eq!(unsafe { amplification_uniform_load(1.0, &raw mut out, null_mut()) }, 257);
                assert_eq!(out.to_bits(), MARK.to_bits());
                // SAFETY: out is writable and null detail is permitted.
                assert_eq!(unsafe { ltb_moment(2e5, 8e4, 1e6, 1e4, 1e10, 0.0, 1.0, 1.0,
                    &raw mut out, null_mut()) }, 1537);
                assert_eq!(out.to_bits(), MARK.to_bits());
            }
        };
    }

    export_tests! {
        value euler_load: rm_stability_euler_load, rm_stability_euler_load_f32 (200_000.0, 1e6, 3000.0);
        value euler_stress: rm_stability_euler_stress, rm_stability_euler_stress_f32 (200_000.0, 100.0);
        value euler_slenderness: rm_stability_euler_slenderness, rm_stability_euler_slenderness_f32 (200_000.0, 250.0);
        value secant_max_stress: rm_stability_secant_max_stress, rm_stability_secant_max_stress_f32 (50.0, 200_000.0, 100.0, 0.25);
        value secant_yield_stress: rm_stability_secant_yield_stress, rm_stability_secant_yield_stress_f32 (250.0, 200_000.0, 100.0, 0.25);
        value johnson_transition: rm_stability_johnson_transition, rm_stability_johnson_transition_f32 (250.0, 200_000.0);
        value johnson_stress: rm_stability_johnson_stress, rm_stability_johnson_stress_f32 (250.0, 200_000.0, 50.0);
        value rankine_stress: rm_stability_rankine_stress, rm_stability_rankine_stress_f32 (250.0, 200_000.0, 100.0);
        value k_braced: rm_stability_k_braced, rm_stability_k_braced_f32 (1.0, 1.0);
        value k_sway: rm_stability_k_sway, rm_stability_k_sway_f32 (1.0, 1.0);
        value torsional_load: rm_stability_torsional_load, rm_stability_torsional_load_f32 (200_000.0, 80_000.0, 1e4, 1e10, 3000.0, 100.0);
        value flexural_torsional_symmetric: rm_stability_flexural_torsional_symmetric, rm_stability_flexural_torsional_symmetric_f32 (3.0, 2.0, 0.5);
        value flexural_torsional_load: rm_stability_flexural_torsional_load, rm_stability_flexural_torsional_load_f32 (3.0, 5.0, 4.0, 0.5, 0.25, 2.0);
        value ltb_moment: rm_stability_ltb_moment, rm_stability_ltb_moment_f32 (2e5, 8e4, 1e6, 1e4, 1e10, 3000.0, 1.0, 1.0);
        value ltb_length: rm_stability_ltb_length, rm_stability_ltb_length_f32 (2e5, 8e4, 1e6, 1e4, 1e10,
            c::ltb_moment(2e5, 8e4, 1e6, 1e4, 1e10, 3000.0, 1.0, 1.0).unwrap());
        pair plate_k_compression: rm_stability_plate_k_compression, rm_stability_plate_k_compression_f32 (1.5);
        pair plate_k_biaxial: rm_stability_plate_k_biaxial, rm_stability_plate_k_biaxial_f32 (1.5, 0.5);
        value plate_critical_stress: rm_stability_plate_critical_stress, rm_stability_plate_critical_stress_f32 (4.0, 200_000.0, 0.3, 10.0, 500.0);
        value amplification_uniform_load: rm_stability_amplification_uniform_load, rm_stability_amplification_uniform_load_f32 (0.5);
        value amplification_point_load: rm_stability_amplification_point_load, rm_stability_amplification_point_load_f32 (0.5);
        value amplification_end_moments: rm_stability_amplification_end_moments, rm_stability_amplification_end_moments_f32 (0.5, -0.5);
    }
}

#[rustfmt::skip]
value!("Stepped column factor.", rm_stability_stepped_column_factor, rm_stability_stepped_column_factor_f32, euler::stepped_column_factor, e, i1, l1, n1, i2, l2, n2);
#[rustfmt::skip]
pair!("Euler load foundation.", rm_stability_euler_load_foundation, rm_stability_euler_load_foundation_f32, euler::euler_load_foundation, e, i, l, k_f);
#[rustfmt::skip]
value!("Secant max stress unequal.", rm_stability_secant_max_stress_unequal, rm_stability_secant_max_stress_unequal_f32, secant::secant_max_stress_unequal, sigma, e, slenderness, ecc_a, ecc_b);
#[rustfmt::skip]
value!("Secant yield stress unequal.", rm_stability_secant_yield_stress_unequal, rm_stability_secant_yield_stress_unequal_f32, secant::secant_yield_stress_unequal, yield_stress, e, slenderness, ecc_a, ecc_b);
#[rustfmt::skip]
value!("G for k braced.", rm_stability_g_for_k_braced, rm_stability_g_for_k_braced_f32, alignment::g_for_k_braced, k, gb);
#[rustfmt::skip]
value!("G for k sway.", rm_stability_g_for_k_sway, rm_stability_g_for_k_sway_f32, alignment::g_for_k_sway, k, gb);
#[rustfmt::skip]
pair!("Stability functions.", rm_stability_stability_functions, rm_stability_stability_functions_f32, alignment::stability_functions, p);
#[rustfmt::skip]
value!("Amplification fixed uniform end.", rm_stability_amplification_fixed_uniform_end, rm_stability_amplification_fixed_uniform_end_f32, beamcolumn::amplification_fixed_uniform_end, p);
#[rustfmt::skip]
value!("Amplification fixed uniform mid.", rm_stability_amplification_fixed_uniform_mid, rm_stability_amplification_fixed_uniform_mid_f32, beamcolumn::amplification_fixed_uniform_mid, p);
#[rustfmt::skip]
value!("Amplification fixed point load.", rm_stability_amplification_fixed_point_load, rm_stability_amplification_fixed_point_load_f32, beamcolumn::amplification_fixed_point_load, p);
#[rustfmt::skip]
value!("Deflection amplification uniform load.", rm_stability_deflection_amplification_uniform_load, rm_stability_deflection_amplification_uniform_load_f32, beamcolumn::deflection_amplification_uniform_load, p);
#[rustfmt::skip]
value!("Deflection amplification point load.", rm_stability_deflection_amplification_point_load, rm_stability_deflection_amplification_point_load_f32, beamcolumn::deflection_amplification_point_load, p);
#[rustfmt::skip]
value!("Deflection amplification fixed uniform load.", rm_stability_deflection_amplification_fixed_uniform_load, rm_stability_deflection_amplification_fixed_uniform_load_f32, beamcolumn::deflection_amplification_fixed_uniform_load, p);
#[rustfmt::skip]
value!("Deflection amplification fixed point load.", rm_stability_deflection_amplification_fixed_point_load, rm_stability_deflection_amplification_fixed_point_load_f32, beamcolumn::deflection_amplification_fixed_point_load, p);
#[rustfmt::skip]
value!("Tangent modulus.", rm_stability_tangent_modulus, rm_stability_tangent_modulus_f32, johnson::tangent_modulus, e, sigma_02, n, sigma);
#[rustfmt::skip]
value!("Tangent modulus stress.", rm_stability_tangent_modulus_stress, rm_stability_tangent_modulus_stress_f32, johnson::tangent_modulus_stress, e, sigma_02, n, slenderness);
#[rustfmt::skip]
value!("Ltb moment monosymmetric.", rm_stability_ltb_moment_monosymmetric, rm_stability_ltb_moment_monosymmetric_f32, ltb::ltb_moment_monosymmetric, e, g, iy, j, cw, beta_x, l);
#[rustfmt::skip]
pair!("Plate k compression clamped.", rm_stability_plate_k_compression_clamped, rm_stability_plate_k_compression_clamped_f32, plate::plate_k_compression_clamped, alpha);
#[rustfmt::skip]
value!("Plate k compression free edge.", rm_stability_plate_k_compression_free_edge, rm_stability_plate_k_compression_free_edge_f32, plate::plate_k_compression_free_edge, alpha, nu);
