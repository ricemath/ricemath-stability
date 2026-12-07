//! The pyo3 extension module `pyrmstability._native_pyo3`.
//!
//! This first part holds the error path only. A core [`Error`] becomes the C status that the C
//! library gives for it, and the status becomes the exception class that the ctypes layer
//! (`pyrmstability._errors.check`) raises for the same status, with the same fields. The classes
//! are the class objects of `pyrmstability._errors`, so `except pyrmstability._errors.X` catches
//! the errors of both layers.

use pyo3::exceptions::PyException;
use pyo3::prelude::*;
use ricemath_stability::Error;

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

/// The class of each kind 1 to 6, in the order of `ERRORS` in `pyrmstability._errors`.
const CLASSES: [&str; 6] = [
    "InvalidInputError",
    "NotFiniteError",
    "NotConvergedError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
];

/// The kind name of each kind 0 to 6, as `rm_stability_error_kind_name` gives it.
const KIND_NAMES: [&str; 7] = [
    "ok",
    "invalid_input",
    "not_finite",
    "not_converged",
    "null_pointer",
    "panic",
    "unknown_error",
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

/// The Python exception of a failure: an instance of the class of `pyrmstability._errors` that the
/// ctypes layer raises for the same status, with the same fields and message.
fn to_pyerr(py: Python<'_>, failure: Failure) -> PyResult<PyErr> {
    let errors = PyModule::import(py, "pyrmstability._errors")?;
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
        return Err(pyo3::exceptions::PyValueError::new_err("status 0 is not an error"));
    }
    Err(to_pyerr(py, failure_of_status(status))?)
}

/// The module `pyrmstability._native_pyo3`: the exception classes of `pyrmstability._errors`
/// and the error hook `raise_status`.
#[pymodule]
#[pyo3(name = "_native_pyo3")]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let errors = PyModule::import(m.py(), "pyrmstability._errors")?;
    for name in ["StabilityError"].into_iter().chain(CLASSES) {
        m.add(name, errors.getattr(name)?)?;
    }
    m.add_function(wrap_pyfunction!(raise_status, m)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Error, class_name, failure_of, kind_name};

    #[test]
    fn core_errors_map_to_the_c_kinds() {
        let invalid = Error::InvalidInput {
            name: "e",
            reason: "r",
        };
        assert_eq!(failure_of(&invalid).status, 1);
        assert_eq!(failure_of(&Error::NotFinite).status, 2);
        let steps = failure_of(&Error::NotConverged { steps: 9 });
        assert_eq!((steps.status, steps.found), (3, Some(9)));
    }

    #[test]
    fn statuses_map_to_classes_and_kind_names() {
        assert_eq!(class_name(1 + 256 * 2), "InvalidInputError");
        assert_eq!(class_name(6), "UnknownError");
        assert_eq!(class_name(7), "UnknownError");
        assert_eq!(kind_name(7), "unknown");
        assert_eq!(kind_name(5), "panic");
    }
}
