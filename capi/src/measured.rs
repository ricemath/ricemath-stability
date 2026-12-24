//! Measured exports: `*_u` (f64) and `*_f32_u`, one per plain call.
//!
//! Each export takes the plain inputs as measured values, in plain order, and writes one measured
//! output per plain output, then the error detail. It runs the matching propagate export with
//! local buffers and copies them to the caller only after status zero, so a failure leaves every
//! result unchanged.
use super::{RmStabilityErrorDetail, finish, propagate};

/// A measured input: a value and its standard deviation (zero means exact).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RmMeasured<T> {
    /// The nominal value.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
}

/// A measured output: value, standard deviation and note (see the header).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RmMeasuredOut<T> {
    /// The nominal value.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// The note: 0, or kind plus 256 times the input position plus one.
    pub note: i32,
}

type Propagate<T> = unsafe extern "C" fn(
    *const T,
    *const T,
    *const T,
    *mut T,
    *mut T,
    *mut i32,
    *mut T,
    *mut RmStabilityErrorDetail,
) -> i32;

fn run_u<T: Copy, const N: usize, const M: usize>(
    inputs: [RmMeasured<T>; N],
    outs: [*mut RmMeasuredOut<T>; M],
    names: [&'static str; M],
    detail: *mut RmStabilityErrorDetail,
    call: Propagate<T>,
) -> i32 {
    if let Some((_, name)) = outs.iter().zip(names).find(|(p, _)| p.is_null()) {
        return finish(Err(propagate::null_fault(name)), detail);
    }
    let values = inputs.map(|m| m.value);
    let devs = inputs.map(|m| m.std_dev);
    let mut v = [values.first().copied().unwrap_or_else(|| unreachable_zero()); M];
    let mut u = v;
    let mut notes = [0_i32; M];
    // SAFETY: every pointer is to a live local array of the length the export reads or writes; the
    // correlation and gradient pointers are null, which the export accepts.
    let status = unsafe {
        call(
            values.as_ptr(),
            devs.as_ptr(),
            core::ptr::null(),
            v.as_mut_ptr(),
            u.as_mut_ptr(),
            notes.as_mut_ptr(),
            core::ptr::null_mut(),
            detail,
        )
    };
    if status == 0 {
        for (((p, x), s), n) in outs.iter().zip(v).zip(u).zip(notes) {
            // SAFETY: the pointer was checked non-null; the caller promises it is aligned and writable.
            unsafe {
                p.write(RmMeasuredOut { value: x, std_dev: s, note: n });
            }
        }
    }
    status
}

const fn unreachable_zero<T: Copy>() -> T {
    // An export has at least one input, so this is never called.
    loop {}
}

macro_rules! measured {
    ($doc:literal, $n64:ident, $n32:ident, $p64:ident, $p32:ident, [$($a:ident),+], [$($o:ident),+]) => {
        measured!(@one $doc, $n64, f64, $p64, [$($a),+], [$($o),+]);
        measured!(@one $doc, $n32, f32, $p32, [$($a),+], [$($o),+]);
    };
    (@one $doc:literal, $n:ident, $t:ty, $p:ident, [$($a:ident),+], [$($o:ident),+]) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Each output pointer is aligned and writable for one value. `detail` is null, or aligned
        /// and valid for a write of one struct, and it does not overlap another argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $n(
            $($a: RmMeasured<$t>,)+ $($o: *mut RmMeasuredOut<$t>,)+
            detail: *mut RmStabilityErrorDetail,
        ) -> i32 {
            run_u([$($a),+], [$($o),+], [$(stringify!($o)),+], detail, propagate::$p)
        }
    };
}
