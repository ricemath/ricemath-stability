//! WebAssembly module over `ricemath-stability`: a plain C ABI, no import, no wasm-bindgen.
//!
//! The host writes f64 arguments into the module memory, calls a numbered function and reads the
//! f64 results back; the f32 call rounds arguments to f32. Status 0 is success, else a C code of
//! `ricemath-stability-capi` or [`RM_STABILITY_WASM_BAD_CALL`].
use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_stability::{
    Float, alignment, beamcolumn, euler, johnson, ltb, plate, secant, torsional,
};
use ricemath_stability_capi::{RmStabilityErrorDetail, fault_of};

/// Status of a call with a wrong argument count, an unknown function number or a list that is too long.
pub const RM_STABILITY_WASM_BAD_CALL: i32 = 100;
/// The largest number of values in the argument list.
pub const MAX_VALUES: usize = 16_777_216;

/// Why a call failed.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// A wrong argument count, an unknown function number or a list that is too long.
    BadCall(&'static str),
    /// An error of the core function.
    Core(ricemath_stability_capi::Fault),
}

impl Fault {
    /// The detail record of the C library for this fault.
    #[must_use]
    pub fn detail(&self) -> RmStabilityErrorDetail {
        match self {
            Self::Core(fault) => fault.detail(),
            Self::BadCall(text) => {
                let mut d = empty_detail();
                d.code = RM_STABILITY_WASM_BAD_CALL;
                for (dst, src) in d.reason.iter_mut().zip(text.bytes().take(127)) {
                    *dst = c_char::from_ne_bytes([src]);
                }
                d
            }
        }
    }
}

#[rustfmt::skip]
const fn empty_detail() -> RmStabilityErrorDetail {
    RmStabilityErrorDetail { code: 0, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0,
        found_value: 0.0, field: [0; 32], reason: [0; 128] }
}

type Run = fn(&[f64], &mut Vec<f64>) -> Result<(), Fault>;
#[rustfmt::skip]
struct Entry { name: &'static CStr, run64: Run, run32: Run }
macro_rules! emit {
    (v, $r:expr, $o:expr) => {
        $o.push($r.to_f64())
    };
    (p, $r:expr, $o:expr) => {
        $o.extend($r.iter().map(|x| x.to_f64()))
    };
}

macro_rules! table {
    ($( $name:literal $kind:ident $core:path [$($a:ident),+]; )+) => {
        /// Names of the functions; the index is the function number.
        pub const FUNCTION_NAMES: [&CStr; 40] = [$($name),+];

        const TABLE: [Entry; 40] = [$({
            fn run<T: Float>(args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
                let names: &[&'static str] = &[$(stringify!($a)),+];
                let mut it = args.iter().map(|&v| T::from_f64(v));
                $( let $a = it.next().ok_or(Fault::BadCall("wrong argument count"))?; )+
                if it.next().is_some() {
                    return Err(Fault::BadCall("wrong argument count"));
                }
                let r = $core($($a),+).map_err(|e| Fault::Core(fault_of(&e, names)))?;
                emit!($kind, r, out);
                Ok(())
            }
            Entry { name: $name, run64: run::<f64>, run32: run::<f32> }
        }),+];
    };
}

table! {
    c"euler_load" v euler::euler_load [e, i, l_eff];
    c"stepped_column_factor" v euler::stepped_column_factor [e, i1, l1, n1, i2, l2, n2];
    c"euler_load_foundation" p euler::euler_load_foundation [e, i, l, k_f];
    c"euler_stress" v euler::euler_stress [e, slenderness];
    c"euler_slenderness" v euler::euler_slenderness [e, stress];
    c"secant_max_stress" v secant::secant_max_stress [sigma, e, slenderness, ecc];
    c"secant_yield_stress" v secant::secant_yield_stress [yield_stress, e, slenderness, ecc];
    c"secant_max_stress_unequal" v secant::secant_max_stress_unequal [sigma, e, slenderness, ecc_a, ecc_b];
    c"secant_yield_stress_unequal" v secant::secant_yield_stress_unequal [yield_stress, e, slenderness, ecc_a, ecc_b];
    c"k_braced" v alignment::k_braced [ga, gb];
    c"k_sway" v alignment::k_sway [ga, gb];
    c"g_for_k_braced" v alignment::g_for_k_braced [k, gb];
    c"g_for_k_sway" v alignment::g_for_k_sway [k, gb];
    c"stability_functions" p alignment::stability_functions [p];
    c"amplification_uniform_load" v beamcolumn::amplification_uniform_load [p];
    c"amplification_point_load" v beamcolumn::amplification_point_load [p];
    c"amplification_end_moments" v beamcolumn::amplification_end_moments [p, beta];
    c"amplification_fixed_uniform_end" v beamcolumn::amplification_fixed_uniform_end [p];
    c"amplification_fixed_uniform_mid" v beamcolumn::amplification_fixed_uniform_mid [p];
    c"amplification_fixed_point_load" v beamcolumn::amplification_fixed_point_load [p];
    c"deflection_amplification_uniform_load" v beamcolumn::deflection_amplification_uniform_load [p];
    c"deflection_amplification_point_load" v beamcolumn::deflection_amplification_point_load [p];
    c"deflection_amplification_fixed_uniform_load" v beamcolumn::deflection_amplification_fixed_uniform_load [p];
    c"deflection_amplification_fixed_point_load" v beamcolumn::deflection_amplification_fixed_point_load [p];
    c"johnson_transition" v johnson::johnson_transition [yield_stress, e];
    c"johnson_stress" v johnson::johnson_stress [yield_stress, e, slenderness];
    c"rankine_stress" v johnson::rankine_stress [yield_stress, e, slenderness];
    c"tangent_modulus" v johnson::tangent_modulus [e, sigma_02, n, sigma];
    c"tangent_modulus_stress" v johnson::tangent_modulus_stress [e, sigma_02, n, slenderness];
    c"ltb_moment" v ltb::ltb_moment [e, g, iy, j, cw, l, k, kw];
    c"ltb_length" v ltb::ltb_length [e, g, iy, j, cw, m];
    c"ltb_moment_monosymmetric" v ltb::ltb_moment_monosymmetric [e, g, iy, j, cw, beta_x, l];
    c"plate_k_compression" p plate::plate_k_compression [alpha];
    c"plate_k_biaxial" p plate::plate_k_biaxial [alpha, phi];
    c"plate_critical_stress" v plate::plate_critical_stress [k, e, nu, t, b];
    c"plate_k_compression_clamped" p plate::plate_k_compression_clamped [alpha];
    c"plate_k_compression_free_edge" v plate::plate_k_compression_free_edge [alpha, nu];
    c"torsional_load" v torsional::torsional_load [e, g, j, cw, l_z, r0];
    c"flexural_torsional_symmetric" v torsional::flexural_torsional_symmetric [py, pz, h];
    c"flexural_torsional_load" v torsional::flexural_torsional_load [px, py, pz, x0, y0, r0];
}

/// Call function `function` with `args` in the type `T`; the result list goes to `out`.
///
/// # Errors
/// [`Fault::BadCall`] for a wrong count, an unknown number or a list above [`MAX_VALUES`] values
/// (`out` is empty); [`Fault::Core`] for an error of the core function.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    let outcome = match usize::try_from(function).ok().and_then(|i| TABLE.get(i)) {
        _ if args.len() > MAX_VALUES => Err(Fault::BadCall("too many values")),
        None => Err(Fault::BadCall("unknown function")),
        Some(e) if T::MANTISSA_DIGITS == f32::MANTISSA_DIGITS => (e.run32)(args, out),
        Some(e) => (e.run64)(args, out),
    };
    outcome.inspect_err(|_| out.clear())
}

struct State {
    args: Vec<f64>,
    result: Vec<f64>,
    detail: RmStabilityErrorDetail,
}

std::thread_local! {
    static STATE: RefCell<State> = const {
        RefCell::new(State { args: Vec::new(), result: Vec::new(), detail: empty_detail() })
    };
}

fn address<P>(p: *const P) -> u32 {
    u32::try_from(p.addr()).unwrap_or(0)
}

#[rustfmt::skip]
fn run(function: u32, narrow: bool) -> i32 {
    STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let s = &mut *guard;
        let outcome = if narrow { call::<f32>(function, &s.args, &mut s.result) } else { call::<f64>(function, &s.args, &mut s.result) };
        s.detail = outcome.err().map_or_else(empty_detail, |f| f.detail());
        s.detail.code
    })
}
/// Size the argument list to `count` values (zero filled); its address, 0 above 16777216.
#[unsafe(no_mangle)]
pub extern "C" fn rm_stability_wasm_args(count: u32) -> u32 {
    let Some(n) = usize::try_from(count).ok().filter(|&n| n <= MAX_VALUES) else {
        return 0;
    };
    STATE.with(|cell| {
        let mut s = cell.borrow_mut();
        s.args.clear();
        s.args.resize(n, 0.0);
        address(s.args.as_ptr())
    })
}

/// Uncertainty calls: the propagate exports of the C library, in the order of `TABLE`.
mod uncertain {
    use super::{Fault, RmStabilityErrorDetail, STATE, empty_detail};
    use ricemath_stability_capi::propagate;
    type Prop = unsafe extern "C" fn(
        *const f64,
        *const f64,
        *const f64,
        *mut f64,
        *mut f64,
        *mut i32,
        *mut f64,
        *mut RmStabilityErrorDetail,
    ) -> i32;
    /// Propagate export, number of inputs, number of outputs.
    #[rustfmt::skip]
    const PROPS: [(Prop, usize, usize); 40] = [
        (propagate::rm_stability_euler_load_propagate, 3, 1),
        (propagate::rm_stability_stepped_column_factor_propagate, 7, 1),
        (propagate::rm_stability_euler_load_foundation_propagate, 4, 2),
        (propagate::rm_stability_euler_stress_propagate, 2, 1),
        (propagate::rm_stability_euler_slenderness_propagate, 2, 1),
        (propagate::rm_stability_secant_max_stress_propagate, 4, 1),
        (propagate::rm_stability_secant_yield_stress_propagate, 4, 1),
        (propagate::rm_stability_secant_max_stress_unequal_propagate, 5, 1),
        (propagate::rm_stability_secant_yield_stress_unequal_propagate, 5, 1),
        (propagate::rm_stability_k_braced_propagate, 2, 1),
        (propagate::rm_stability_k_sway_propagate, 2, 1),
        (propagate::rm_stability_g_for_k_braced_propagate, 2, 1),
        (propagate::rm_stability_g_for_k_sway_propagate, 2, 1),
        (propagate::rm_stability_stability_functions_propagate, 1, 2),
        (propagate::rm_stability_amplification_uniform_load_propagate, 1, 1),
        (propagate::rm_stability_amplification_point_load_propagate, 1, 1),
        (propagate::rm_stability_amplification_end_moments_propagate, 2, 1),
        (propagate::rm_stability_amplification_fixed_uniform_end_propagate, 1, 1),
        (propagate::rm_stability_amplification_fixed_uniform_mid_propagate, 1, 1),
        (propagate::rm_stability_amplification_fixed_point_load_propagate, 1, 1),
        (propagate::rm_stability_deflection_amplification_uniform_load_propagate, 1, 1),
        (propagate::rm_stability_deflection_amplification_point_load_propagate, 1, 1),
        (propagate::rm_stability_deflection_amplification_fixed_uniform_load_propagate, 1, 1),
        (propagate::rm_stability_deflection_amplification_fixed_point_load_propagate, 1, 1),
        (propagate::rm_stability_johnson_transition_propagate, 2, 1),
        (propagate::rm_stability_johnson_stress_propagate, 3, 1),
        (propagate::rm_stability_rankine_stress_propagate, 3, 1),
        (propagate::rm_stability_tangent_modulus_propagate, 4, 1),
        (propagate::rm_stability_tangent_modulus_stress_propagate, 4, 1),
        (propagate::rm_stability_ltb_moment_propagate, 8, 1),
        (propagate::rm_stability_ltb_length_propagate, 6, 1),
        (propagate::rm_stability_ltb_moment_monosymmetric_propagate, 7, 1),
        (propagate::rm_stability_plate_k_compression_propagate, 1, 2),
        (propagate::rm_stability_plate_k_biaxial_propagate, 2, 2),
        (propagate::rm_stability_plate_critical_stress_propagate, 5, 1),
        (propagate::rm_stability_plate_k_compression_clamped_propagate, 1, 2),
        (propagate::rm_stability_plate_k_compression_free_edge_propagate, 2, 1),
        (propagate::rm_stability_torsional_load_propagate, 6, 1),
        (propagate::rm_stability_flexural_torsional_symmetric_propagate, 3, 1),
        (propagate::rm_stability_flexural_torsional_load_propagate, 6, 1),
    ];

    /// Run function `function` on the values then the deviations in `args` (inputs are independent).
    /// Result: per output `value, std_dev, note, gradient...` with `note` the C note code.
    pub(super) fn run(function: u32) -> i32 {
        STATE.with(|cell| {
            let mut guard = cell.borrow_mut();
            let s = &mut *guard;
            let entry = usize::try_from(function).ok().and_then(|i| PROPS.get(i));
            let outcome = match entry {
                None => Err(Fault::BadCall("unknown function")),
                Some(&(_, n, _)) if s.args.len() != 2 * n => {
                    Err(Fault::BadCall("wrong argument count"))
                }
                Some(&(f, n, m)) => {
                    let (v, d) = s.args.split_at(n);
                    let mut value = vec![0.0; m];
                    let mut dev = vec![0.0; m];
                    let mut note = vec![0_i32; m];
                    let mut grad = vec![0.0; m * n];
                    let mut detail = empty_detail();
                    // SAFETY: every pointer is valid for the sizes the function reads and writes; the
                    // null correlation pointer means independent inputs.
                    let code = unsafe {
                        f(
                            v.as_ptr(),
                            d.as_ptr(),
                            core::ptr::null(),
                            value.as_mut_ptr(),
                            dev.as_mut_ptr(),
                            note.as_mut_ptr(),
                            grad.as_mut_ptr(),
                            &raw mut detail,
                        )
                    };
                    if code == 0 {
                        s.result.clear();
                        let rows = value.iter().zip(&dev).zip(&note).zip(grad.chunks(n));
                        for (((v, u), k), g) in rows {
                            s.result.extend([*v, *u, f64::from(*k)]);
                            s.result.extend_from_slice(g);
                        }
                        Ok(())
                    } else {
                        s.detail = detail;
                        s.result.clear();
                        return code;
                    }
                }
            };
            s.detail = outcome.err().map_or_else(empty_detail, |f| f.detail());
            if s.detail.code != 0 {
                s.result.clear();
            }
            s.detail.code
        })
    }
}
#[rustfmt::skip]
mod exports {
    use super::{FUNCTION_NAMES, RM_STABILITY_WASM_BAD_CALL, STATE, TABLE, address, run};
    use ricemath_stability_capi::rm_stability_error_kind_name;
    /// Run function `function` in f64; the status.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_stability_wasm_call(function: u32) -> i32 { run(function, false) }
    /// Run function `function` with the values and then the standard deviations in the argument list
    /// (inputs independent); the status. The result has `value, std_dev, note, gradient...` per output.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_stability_wasm_propagate(function: u32) -> i32 { super::uncertain::run(function) }
    /// Run function `function` in f32; the status.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_stability_wasm_call_f32(function: u32) -> i32 { run(function, true) }
    /// Address of the result list.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_stability_wasm_result_ptr() -> u32 { STATE.with(|c| address(c.borrow().result.as_ptr())) }
    /// Length of the result list.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_stability_wasm_result_len() -> u32 { STATE.with(|c| u32::try_from(c.borrow().result.len()).unwrap_or(0)) }
    /// Address of the detail record of the last call.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_stability_wasm_error_ptr() -> u32 { STATE.with(|c| address(&raw const c.borrow().detail)) }
    /// Number of functions.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_stability_wasm_function_count() -> u32 { u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0) }
    /// Address of the name of a function, 0 if unknown.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_stability_wasm_function_name(function: u32) -> u32 {
        usize::try_from(function).ok().and_then(|i| TABLE.get(i)).map_or(0, |e| address(e.name.as_ptr()))
    }
    /// Address of the name of a status.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_stability_wasm_status_name(status: i32) -> u32 {
        if status == RM_STABILITY_WASM_BAD_CALL { address(c"bad_call".as_ptr()) } else { address(rm_stability_error_kind_name(status)) }
    }
    /// Address of the version text.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_stability_wasm_version() -> u32 { address(c"0.1.2".as_ptr()) }
}
pub use exports::*;
#[cfg(test)]
mod tests {
    use super::*;
    fn check(function: u32, args: &[f64], want64: &[f64], want32: &[f64]) {
        let mut out = Vec::new();
        call::<f64>(function, args, &mut out).unwrap();
        assert_eq!(out, want64, "f64 function {function}");
        call::<f32>(function, args, &mut out).unwrap();
        assert_eq!(out, want32, "f32 function {function}");
    }
    macro_rules! same {
        ($idx:expr, $core:path, $kind:ident, [$($a:expr),+]) => {{
            fn want<T: Float>(a: &[f64]) -> Vec<f64> {
                let (mut it, mut o) = (a.iter().map(|&v| T::from_f64(v)), Vec::new());
                emit!($kind, $core($({ let _ = stringify!($a); it.next().unwrap() }),+).unwrap(), o);
                o
            }
            let a = [$($a),+];
            check($idx, &a, &want::<f64>(&a), &want::<f32>(&a));
        }};
    }
    #[test]
    #[rustfmt::skip]
    fn core_bits() {
        same!(0, euler::euler_load, v, [200e9, 8e-6, 3.0]); same!(1, euler::stepped_column_factor, v, [200e9, 8e-6, 1.5, 1.0, 4e-6, 1.5, 1.0]);
        same!(2, euler::euler_load_foundation, p, [200e9, 8e-6, 3.0, 1e5]); same!(3, euler::euler_stress, v, [200e9, 80.0]);
        same!(4, euler::euler_slenderness, v, [200e9, 250e6]);
        same!(5, secant::secant_max_stress, v, [100e6, 200e9, 80.0, 0.1]);
        same!(6, secant::secant_yield_stress, v, [250e6, 200e9, 80.0, 0.1]); same!(7, secant::secant_max_stress_unequal, v, [100e6, 200e9, 80.0, 0.05, 0.1]);
        same!(8, secant::secant_yield_stress_unequal, v, [250e6, 200e9, 80.0, 0.05, 0.1]); same!(9, alignment::k_braced, v, [1.0, 2.0]);
        same!(10, alignment::k_sway, v, [1.0, 2.0]); same!(11, alignment::g_for_k_braced, v, [0.8, 1.0]);
        same!(12, alignment::g_for_k_sway, v, [1.5, 1.0]); same!(13, alignment::stability_functions, p, [0.5]);
        same!(14, beamcolumn::amplification_uniform_load, v, [0.5]);
        same!(15, beamcolumn::amplification_point_load, v, [0.5]);
        same!(16, beamcolumn::amplification_end_moments, v, [0.5, 0.5]); same!(17, beamcolumn::amplification_fixed_uniform_end, v, [0.5]);
        same!(18, beamcolumn::amplification_fixed_uniform_mid, v, [0.5]); same!(19, beamcolumn::amplification_fixed_point_load, v, [0.5]);
        same!(20, beamcolumn::deflection_amplification_uniform_load, v, [0.5]); same!(21, beamcolumn::deflection_amplification_point_load, v, [0.5]);
        same!(22, beamcolumn::deflection_amplification_fixed_uniform_load, v, [0.5]); same!(23, beamcolumn::deflection_amplification_fixed_point_load, v, [0.5]);
        same!(24, johnson::johnson_transition, v, [250e6, 200e9]);
        same!(25, johnson::johnson_stress, v, [250e6, 200e9, 60.0]);
        same!(26, johnson::rankine_stress, v, [250e6, 200e9, 60.0]); same!(27, johnson::tangent_modulus, v, [70e9, 250e6, 10.0, 100e6]);
        same!(28, johnson::tangent_modulus_stress, v, [70e9, 250e6, 10.0, 60.0]); same!(29, ltb::ltb_moment, v, [200e9, 77e9, 1e-6, 1e-8, 1e-9, 4.0, 1.0, 1.0]);
        same!(30, ltb::ltb_length, v, [200e9, 77e9, 1e-6, 1e-8, 1e-9, 1e4]); same!(31, ltb::ltb_moment_monosymmetric, v, [200e9, 77e9, 1e-6, 1e-8, 1e-9, 0.01, 4.0]);
        same!(32, plate::plate_k_compression, p, [1.5]); same!(33, plate::plate_k_biaxial, p, [1.5, 0.5]);
        same!(34, plate::plate_critical_stress, v, [4.0, 200e9, 0.3, 0.01, 0.5]);
        same!(35, plate::plate_k_compression_clamped, p, [1.5]);
        same!(36, plate::plate_k_compression_free_edge, v, [1.5, 0.3]); same!(37, torsional::torsional_load, v, [200e9, 77e9, 1e-8, 1e-9, 3.0, 0.1]);
        same!(38, torsional::flexural_torsional_symmetric, v, [1e6, 2e6, 0.8]); same!(39, torsional::flexural_torsional_load, v, [1e6, 2e6, 3e6, 0.01, 0.02, 0.1]);
    }
    fn status_of(function: u32, args: &[f64]) -> (i32, usize, RmStabilityErrorDetail) {
        let _ = rm_stability_wasm_args(u32::try_from(args.len()).unwrap());
        STATE.with(|c| c.borrow_mut().args.copy_from_slice(args));
        let status = rm_stability_wasm_call(function);
        STATE.with(|c| (status, c.borrow().result.len(), c.borrow().detail))
    }
    #[test]
    #[rustfmt::skip]
    fn one_core_error_per_module_gives_its_code_and_field() {
        let cases: [(u32, &[f64], &str); 8] = [
            (0, &[-1.0, 8e-6, 3.0], "e"),
            (5, &[100e6, -1.0, 80.0, 0.1], "e"),
            (9, &[-1.0, 2.0], "ga"),
            (14, &[f64::NAN], "p"),
            (24, &[-1.0, 200e9], "yield_stress"),
            (29, &[-1.0, 77e9, 1e-6, 1e-8, 1e-9, 4.0, 1.0, 1.0], "e"),
            (34, &[4.0, -1.0, 0.3, 0.01, 0.5], "e"),
            (37, &[-1.0, 77e9, 1e-8, 1e-9, 3.0, 0.1], "e"),
        ];
        for (function, args, name) in cases {
            let (status, len, detail) = status_of(function, args);
            assert_eq!(status & 255, 1, "function {function}");
            assert_ne!(status >> 8, 0, "function {function}");
            assert_eq!((len, detail.code), (0, status));
            let got = detail.field.iter().map(|c| c.to_ne_bytes()[0]);
            assert_eq!(got.take_while(|b| *b != 0).collect::<Vec<u8>>(), name.as_bytes());
        }
    }
    #[test]
    #[rustfmt::skip]
    fn a_wrong_call_gives_100_and_an_empty_result() {
        for (function, args) in [(0_u32, &[1.0, 2.0][..]), (0, &[1.0; 4]), (40, &[1.0]), (u32::MAX, &[])] {
            let (status, len, detail) = status_of(function, args);
            assert_eq!((status, len, detail.code), (RM_STABILITY_WASM_BAD_CALL, 0, 100));
        }
        let mut out = vec![1.0];
        let big = vec![0.0; MAX_VALUES + 1];
        assert!(matches!(call::<f64>(0, &big, &mut out), Err(Fault::BadCall(_))));
        assert_eq!(out, Vec::<f64>::new());
    }
    #[test]
    #[rustfmt::skip]
    fn names_and_counts() {
        assert_eq!((FUNCTION_NAMES.len(), rm_stability_wasm_function_count()), (40, 40));
        assert_eq!(rm_stability_wasm_function_name(40), 0);
        assert!(FUNCTION_NAMES.iter().zip(TABLE.iter()).all(|(n, e)| *n == e.name));
    }
}
