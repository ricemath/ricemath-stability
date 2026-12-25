//! The pyo3 extension module `pyrmathstability._native_pyo3`.
//!
//! A core [`Error`] becomes the C status that the C library gives for it, and the status becomes
//! the exception class that the ctypes layer (`pyrmathstability._errors.check`) raises for the same
//! status, with the same fields. The classes are the class objects of `pyrmathstability._errors`, so
//! `except pyrmathstability._errors.X` catches the errors of both layers.
//!
//! Every public function of the ctypes layer is here with the same name and parameter names, in
//! f64 and in f32 (suffix `_f32`). The math runs with the GIL released: it has no Python callback.
//! The ctypes layer has no slice function, so no function here takes a buffer.

mod keep;

use pyo3::exceptions::PyException;
use pyo3::prelude::*;
use ricemath_stability::{
    Error, alignment, beamcolumn, euler, johnson, ltb, plate, secant, torsional,
};

/// The C status of an invalid input.
const INVALID_INPUT: i32 = 1;
/// The C status of a result that is not finite.
const NOT_FINITE: i32 = 2;
/// The C status of a root search that did not converge.
const NOT_CONVERGED: i32 = 3;
/// The C status of a null pointer.
const NULL_POINTER: i32 = 4;
/// The C status of a caught panic.
const PANIC: i32 = 5;
/// The C status of an error kind that the C library does not know.
const UNKNOWN_ERROR: i32 = 6;

/// The class of each kind 1 to 6, in the order of `ERRORS` in `pyrmathstability._errors`.
const CLASSES: [&str; 6] = [
    "InvalidInputError",
    "NotFiniteError",
    "NotConvergedError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
];

/// The kind name of each kind 0 to 7, as `rm_stability_error_kind_name` gives it.
const KIND_NAMES: [&str; 8] = [
    "ok",
    "invalid_input",
    "not_finite",
    "not_converged",
    "null_pointer",
    "panic",
    "unknown_error",
    "jump",
];

/// One failure: the C status and the detail values that the C library writes for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Failure {
    /// The C status: the kind plus 256 times the argument position plus 1.
    status: i32,
    /// The core input name, or empty.
    name: &'static str,
    /// What is wrong, or empty.
    reason: &'static str,
    /// The detail value `found` (the steps of a root search), if set.
    found: Option<u64>,
}

/// The failure of a core error, with the status and detail that the C library gives for it when
/// the input name is not in the argument list.
fn failure_of(e: &Error) -> Failure {
    let mut failure = Failure {
        status: UNKNOWN_ERROR,
        name: "",
        reason: "",
        found: None,
    };
    match e {
        Error::InvalidInput { name, reason } => {
            failure.status = INVALID_INPUT;
            failure.name = name;
            failure.reason = reason;
        }
        Error::NotFinite => failure.status = NOT_FINITE,
        Error::NotConverged { steps } => {
            failure.status = NOT_CONVERGED;
            failure.found = Some(u64::from(*steps));
        }
        _ => {}
    }
    failure
}

/// The class name of a status: the class of its kind, or `UnknownError`.
fn class_name(status: i32) -> &'static str {
    usize::try_from(status & 255)
        .ok()
        .and_then(|kind| kind.checked_sub(1))
        .and_then(|index| CLASSES.get(index))
        .copied()
        .unwrap_or("UnknownError")
}

/// The kind name of a status, as `rm_stability_error_kind_name` gives it.
fn kind_name(status: i32) -> &'static str {
    usize::try_from(status & 255)
        .ok()
        .and_then(|kind| KIND_NAMES.get(kind))
        .copied()
        .unwrap_or("unknown")
}

/// The Python exception of a failure: an instance of the class of `pyrmathstability._errors` that the
/// ctypes layer raises for the same status, with the same fields and message.
fn to_pyerr(py: Python<'_>, failure: Failure) -> PyResult<PyErr> {
    let errors = PyModule::import(py, "pyrmathstability._errors")?;
    let class = errors.getattr(class_name(failure.status))?;
    let exception = class.call_method1("__new__", (&class,))?;
    let kind = kind_name(failure.status);
    let high = failure.status >> 8;
    exception.setattr("status", failure.status)?;
    exception.setattr("kind", failure.status & 255)?;
    exception.setattr("kind_name", kind)?;
    exception.setattr("name", failure.name)?;
    exception.setattr("reason", failure.reason)?;
    exception.setattr("position", (high != 0).then(|| high - 1))?;
    if let Some(found) = failure.found {
        exception.setattr("found", found)?;
    }
    let message = format!("{kind}: {}: {}", failure.name, failure.reason);
    py.get_type::<PyException>()
        .call_method1("__init__", (&exception, message))?;
    Ok(PyErr::from_value(exception))
}

/// The failure of a status: the core error of that kind for kinds 1 to 3, the C detail of the
/// C boundary for kinds 4 and 5, and an empty detail otherwise. The position bits are kept.
fn failure_of_status(status: i32) -> Failure {
    let mut failure = match status & 255 {
        INVALID_INPUT => failure_of(&Error::InvalidInput {
            name: "length",
            reason: "must be finite and greater than 0",
        }),
        NOT_FINITE => failure_of(&Error::NotFinite),
        NOT_CONVERGED => failure_of(&Error::NotConverged { steps: 17 }),
        NULL_POINTER => Failure {
            status,
            name: "out",
            reason: "the pointer is null",
            found: None,
        },
        PANIC => Failure {
            status,
            name: "",
            reason: "the library had an internal error",
            found: None,
        },
        _ => Failure {
            status,
            name: "",
            reason: "",
            found: None,
        },
    };
    failure.status = status;
    failure
}

/// Raise the error of a C status as the pyo3 layer does: `ValueError` for status 0 (no error).
///
/// A test hook of the error path; the function bindings of later parts raise through the same
/// conversion.
#[pyfunction]
fn raise_status(py: Python<'_>, status: i32) -> PyResult<()> {
    if status == 0 {
        return Err(pyo3::exceptions::PyValueError::new_err(
            "status 0 is not an error",
        ));
    }
    Err(to_pyerr(py, failure_of_status(status))?)
}

/// The C status of a kind plus the position of the input name of an invalid input in `inputs`,
/// and the name and reason cut to the bytes that the C detail holds, as the C library gives them.
fn failure_in(e: &Error, inputs: &[&str]) -> Failure {
    let mut failure = failure_of(e);
    let position = match e {
        Error::InvalidInput { name, .. } => inputs.iter().position(|input| input == name),
        _ => None,
    };
    if let Some(k) = position.and_then(|k| i32::try_from(k).ok()) {
        failure.status = failure
            .status
            .saturating_add(256_i32.saturating_mul(k.saturating_add(1)));
    }
    failure.name = cut(failure.name, 31);
    failure.reason = cut(failure.reason, 127);
    failure
}

/// The first `bytes` bytes of `text` at most, ended at a character boundary.
fn cut(text: &str, bytes: usize) -> &str {
    let mut end = text.len().min(bytes);
    while !text.is_char_boundary(end) {
        end = end.saturating_sub(1);
    }
    text.get(..end).unwrap_or("")
}

/// The value of a core result, or the exception that the ctypes layer raises for its error.
fn finish<T>(inputs: &[&str], result: Result<T, Error>) -> PyResult<T> {
    result.map_err(|e| {
        Python::attach(|py| match to_pyerr(py, failure_in(&e, inputs)) {
            Ok(err) | Err(err) => err,
        })
    })
}

/// The pair of a core result as an instance of the class `class` of `pyrmathstability._types`.
fn pair_of<T: Into<f64>>(
    class: &str,
    inputs: &[&str],
    result: Result<[T; 2], Error>,
) -> PyResult<Py<PyAny>> {
    let [first, second] = finish(inputs, result)?;
    Python::attach(|py| {
        let types = PyModule::import(py, "pyrmathstability._types")?;
        let pair = types.getattr(class)?.call1((first.into(), second.into()))?;
        Ok(pair.unbind())
    })
}

/// One value function in f64 and f32, with the GIL released around the core call.
macro_rules! value {
    ($n64:ident, $n32:ident, $core:path, $($a:ident),+) => {
        #[doc = concat!("Call ", stringify!($n64), "; raise StabilityError on failure.")]
        #[pyfunction]
        fn $n64($($a: f64),+) -> PyResult<f64> {
            let result = Python::attach(|py| py.detach(|| $core($($a),+)));
            finish(&[$(stringify!($a)),+], result)
        }
        #[doc = concat!("Call ", stringify!($n32), "; raise StabilityError on failure.")]
        #[pyfunction]
        fn $n32($($a: f32),+) -> PyResult<f32> {
            let result = Python::attach(|py| py.detach(|| $core($($a),+)));
            finish(&[$(stringify!($a)),+], result)
        }
    };
}

/// One pair function in f64 and f32, with the GIL released around the core call.
macro_rules! pair {
    ($n64:ident, $n32:ident, $core:path, $class:literal, $($a:ident),+) => {
        #[doc = concat!("Call ", stringify!($n64), "; raise StabilityError on failure.")]
        #[pyfunction]
        fn $n64($($a: f64),+) -> PyResult<Py<PyAny>> {
            let result = Python::attach(|py| py.detach(|| $core($($a),+)));
            pair_of($class, &[$(stringify!($a)),+], result)
        }
        #[doc = concat!("Call ", stringify!($n32), "; raise StabilityError on failure.")]
        #[pyfunction]
        fn $n32($($a: f32),+) -> PyResult<Py<PyAny>> {
            let result = Python::attach(|py| py.detach(|| $core($($a),+)));
            pair_of($class, &[$(stringify!($a)),+], result)
        }
    };
}

/// The functions, their names and their registration.
macro_rules! table {
    (values { $($v64:ident $v32:ident $vcore:path [$($va:ident)+];)* }
     pairs { $($p64:ident $p32:ident $pcore:path, $class:literal [$($pa:ident)+];)* }) => {
        $(value!($v64, $v32, $vcore, $($va),+);)*
        $(pair!($p64, $p32, $pcore, $class, $($pa),+);)*
        /// The public function names of the module.
        const FUNCTIONS: &[&str] = &[
            $(stringify!($v64), stringify!($v32),)*
            $(stringify!($p64), stringify!($p32),)*
        ];
        /// Add every function to the module.
        fn add_functions(m: &Bound<'_, PyModule>) -> PyResult<()> {
            $(
                m.add_function(wrap_pyfunction!($v64, m)?)?;
                m.add_function(wrap_pyfunction!($v32, m)?)?;
            )*
            $(
                m.add_function(wrap_pyfunction!($p64, m)?)?;
                m.add_function(wrap_pyfunction!($p32, m)?)?;
            )*
            Ok(())
        }
    };
}

table! {
    values {
        euler_load euler_load_f32 euler::euler_load [e i l_eff];
        euler_stress euler_stress_f32 euler::euler_stress [e slenderness];
        euler_slenderness euler_slenderness_f32 euler::euler_slenderness [e stress];
        secant_max_stress secant_max_stress_f32 secant::secant_max_stress [sigma e slenderness ecc];
        secant_yield_stress secant_yield_stress_f32 secant::secant_yield_stress
            [yield_stress e slenderness ecc];
        johnson_transition johnson_transition_f32 johnson::johnson_transition [yield_stress e];
        johnson_stress johnson_stress_f32 johnson::johnson_stress [yield_stress e slenderness];
        rankine_stress rankine_stress_f32 johnson::rankine_stress [yield_stress e slenderness];
        k_braced k_braced_f32 alignment::k_braced [ga gb];
        k_sway k_sway_f32 alignment::k_sway [ga gb];
        torsional_load torsional_load_f32 torsional::torsional_load [e g j cw l_z r0];
        flexural_torsional_symmetric flexural_torsional_symmetric_f32
            torsional::flexural_torsional_symmetric [py pz h];
        flexural_torsional_load flexural_torsional_load_f32 torsional::flexural_torsional_load
            [px py pz x0 y0 r0];
        ltb_moment ltb_moment_f32 ltb::ltb_moment [e g iy j cw l k kw];
        ltb_length ltb_length_f32 ltb::ltb_length [e g iy j cw m];
        plate_critical_stress plate_critical_stress_f32 plate::plate_critical_stress [k e nu t b];
        amplification_uniform_load amplification_uniform_load_f32
            beamcolumn::amplification_uniform_load [p];
        amplification_point_load amplification_point_load_f32
            beamcolumn::amplification_point_load [p];
        amplification_end_moments amplification_end_moments_f32
            beamcolumn::amplification_end_moments [p beta];
        stepped_column_factor stepped_column_factor_f32 euler::stepped_column_factor
            [e i1 l1 n1 i2 l2 n2];
        secant_max_stress_unequal secant_max_stress_unequal_f32
            secant::secant_max_stress_unequal [sigma e slenderness ecc_a ecc_b];
        secant_yield_stress_unequal secant_yield_stress_unequal_f32
            secant::secant_yield_stress_unequal [yield_stress e slenderness ecc_a ecc_b];
        g_for_k_braced g_for_k_braced_f32 alignment::g_for_k_braced [k gb];
        g_for_k_sway g_for_k_sway_f32 alignment::g_for_k_sway [k gb];
        amplification_fixed_uniform_end amplification_fixed_uniform_end_f32
            beamcolumn::amplification_fixed_uniform_end [p];
        amplification_fixed_uniform_mid amplification_fixed_uniform_mid_f32
            beamcolumn::amplification_fixed_uniform_mid [p];
        amplification_fixed_point_load amplification_fixed_point_load_f32
            beamcolumn::amplification_fixed_point_load [p];
        deflection_amplification_uniform_load deflection_amplification_uniform_load_f32
            beamcolumn::deflection_amplification_uniform_load [p];
        deflection_amplification_point_load deflection_amplification_point_load_f32
            beamcolumn::deflection_amplification_point_load [p];
        deflection_amplification_fixed_uniform_load deflection_amplification_fixed_uniform_load_f32
            beamcolumn::deflection_amplification_fixed_uniform_load [p];
        deflection_amplification_fixed_point_load deflection_amplification_fixed_point_load_f32
            beamcolumn::deflection_amplification_fixed_point_load [p];
        tangent_modulus tangent_modulus_f32 johnson::tangent_modulus [e sigma_02 n sigma];
        tangent_modulus_stress tangent_modulus_stress_f32 johnson::tangent_modulus_stress
            [e sigma_02 n slenderness];
        ltb_moment_monosymmetric ltb_moment_monosymmetric_f32 ltb::ltb_moment_monosymmetric
            [e g iy j cw beta_x l];
        plate_k_compression_free_edge plate_k_compression_free_edge_f32
            plate::plate_k_compression_free_edge [alpha nu];
    }
    pairs {
        plate_k_compression plate_k_compression_f32 plate::plate_k_compression, "PlateResult"
            [alpha];
        plate_k_biaxial plate_k_biaxial_f32 plate::plate_k_biaxial, "PlateResult" [alpha phi];
        euler_load_foundation euler_load_foundation_f32 euler::euler_load_foundation,
            "FoundationResult" [e i l k_f];
        stability_functions stability_functions_f32 alignment::stability_functions,
            "StabilityFunctions" [p];
        plate_k_compression_clamped plate_k_compression_clamped_f32
            plate::plate_k_compression_clamped, "PlateResult" [alpha];
    }
}

/// The public class names of `pyrmathstability._types` that the module gives again.
const TYPES: [&str; 4] = [
    "LibraryNotFoundError",
    "FoundationResult",
    "StabilityFunctions",
    "PlateResult",
];

/// The module `pyrmathstability._native_pyo3`: the exception classes of `pyrmathstability._errors`,
/// the result classes of `pyrmathstability._types`, every function of the ctypes layer, the error
/// hook `raise_status`, `__version__` and `__all__`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let errors = PyModule::import(m.py(), "pyrmathstability._errors")?;
    for name in ["StabilityError"].into_iter().chain(CLASSES) {
        m.add(name, errors.getattr(name)?)?;
    }
    let types = PyModule::import(m.py(), "pyrmathstability._types")?;
    for name in TYPES {
        m.add(name, types.getattr(name)?)?;
    }
    add_functions(m)?;
    m.add_function(wrap_pyfunction!(raise_status, m)?)?;
    m.add("__version__", ricemath_stability::VERSION)?;
    let public: Vec<&str> = ["StabilityError"]
        .into_iter()
        .chain(CLASSES)
        .chain(TYPES)
        .chain(FUNCTIONS.iter().copied())
        .collect();
    m.add("__all__", public)?;
    Ok(())
}
