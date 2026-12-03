//! WebAssembly module over `ricemath-stability`: a plain C ABI, no import, no wasm-bindgen.
//!
//! The host writes the argument list (f64 values) into the module memory, calls a numbered
//! function and reads the result list (f64 values) back. The f32 call rounds each argument to f32
//! and widens each result to f64. Status 0 is success, else the C code of a core error
//! (`ricemath-stability-capi`) or [`RM_STABILITY_WASM_BAD_CALL`].
use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_stability::{
    Float, alignment, beamcolumn, euler, johnson, ltb, plate, secant, torsional,
};
use ricemath_stability_capi::{RmStabilityErrorDetail, fault_of, rm_stability_error_kind_name};

/// Status of a call with a wrong argument count, an unknown function number or a list that is too long.
pub const RM_STABILITY_WASM_BAD_CALL: i32 = 100;
/// The largest number of values in the argument list.
pub const MAX_VALUES: usize = 16_777_216;

/// Why a call failed.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// The call itself is wrong (count, number or length); the text says which.
    BadCall(&'static str),
    /// The core function gave an error.
    Core(ricemath_stability_capi::Fault),
}

impl Fault {
    /// The status code of the fault.
    #[must_use]
    pub fn code(&self) -> i32 {
        self.detail().code
    }

    /// The full detail record of the fault.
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

const fn empty_detail() -> RmStabilityErrorDetail {
    RmStabilityErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}

type Run = fn(&[f64], &mut Vec<f64>) -> Result<(), Fault>;

struct Entry {
    name: &'static CStr,
    run64: Run,
    run32: Run,
}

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
    let entry = usize::try_from(function).ok().and_then(|i| TABLE.get(i));
    let outcome = match entry {
        _ if args.len() > MAX_VALUES => Err(Fault::BadCall("too many values")),
        None => Err(Fault::BadCall("unknown function")),
        Some(e) if T::MANTISSA_DIGITS == f32::MANTISSA_DIGITS => (e.run32)(args, out),
        Some(e) => (e.run64)(args, out),
    };
    if outcome.is_err() {
        out.clear();
    }
    outcome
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

fn run(function: u32, narrow: bool) -> i32 {
    STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let s = &mut *guard;
        let outcome = if narrow {
            call::<f32>(function, &s.args, &mut s.result)
        } else {
            call::<f64>(function, &s.args, &mut s.result)
        };
        s.detail = outcome.err().map_or_else(empty_detail, |f| f.detail());
        s.detail.code
    })
}

/// Size the argument list to `count` values (zero filled); its address, 0 above 16777216.
#[unsafe(no_mangle)]
pub extern "C" fn rm_stability_wasm_args(count: u32) -> u32 {
    let n = usize::try_from(count).unwrap_or(usize::MAX);
    if n > MAX_VALUES {
        return 0;
    }
    STATE.with(|cell| {
        let mut s = cell.borrow_mut();
        s.args.clear();
        s.args.resize(n, 0.0);
        address(s.args.as_ptr())
    })
}

// One-line exports; each is a thin read of the state or the tables.
#[rustfmt::skip]
mod exports {
    use super::*;

    /// Call function `function` in f64; the status.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_stability_wasm_call(function: u32) -> i32 { run(function, false) }
    /// Call function `function` with the arguments rounded to f32; the status.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_stability_wasm_call_f32(function: u32) -> i32 { run(function, true) }
    /// Address of the result list of the last call.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_stability_wasm_result_ptr() -> u32 { STATE.with(|c| address(c.borrow().result.as_ptr())) }
    /// Number of values in the result list of the last call.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_stability_wasm_result_len() -> u32 { STATE.with(|c| u32::try_from(c.borrow().result.len()).unwrap_or(0)) }
    /// Address of the detail record (`RmStabilityErrorDetail`) of the last call.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_stability_wasm_error_ptr() -> u32 { STATE.with(|c| address(&raw const c.borrow().detail)) }
    /// Number of functions.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_stability_wasm_function_count() -> u32 { u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0) }
    /// Address of the static name of function `function`; 0 for an unknown number.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_stability_wasm_function_name(function: u32) -> u32 {
        usize::try_from(function).ok().and_then(|i| TABLE.get(i)).map_or(0, |e| address(e.name.as_ptr()))
    }
    /// Address of the static name of a status.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_stability_wasm_status_name(status: i32) -> u32 {
        if status == RM_STABILITY_WASM_BAD_CALL { address(c"bad_call".as_ptr()) } else { address(rm_stability_error_kind_name(status)) }
    }
    /// Address of the static version string.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_stability_wasm_version() -> u32 { address(c"0.1.0".as_ptr()) }
}
pub use exports::*;

