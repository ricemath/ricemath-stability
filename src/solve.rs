//! The private root search of the crate: bisection on a bracket, to the last bit of the type.
//!
//! Design point D5 (`PLAN.md`). No other ricemath crate is a dependency, so the crate has its
//! own small solver. Bisection is slow but sure: it needs only the signs of `f`, it ends on
//! every bracket, and it gives the same bits on every platform. The rows of the effective
//! length factors, the flexural-torsional buckling load and the inverse of the secant formula
//! call it.
//!
//! Method (the fixtures were measured with this order):
//!
//! ```text
//! fa = f(lo); fb = f(hi)
//! fa == 0: return lo;  fb == 0: return hi
//! not (fa < 0 < fb): Err(NotConverged { steps: 0 })   (no bracket: a fault of the caller)
//! repeat at most MAX_STEPS times:
//!     m = lo + (hi - lo) / 2
//!     m <= lo or m >= hi: return lo when |fa| <= |fb|, else hi   (no float between)
//!     fm = f(m)
//!     fm < 0: lo = m, fa = fm;  fm > 0: hi = m, fb = fm;  fm == 0: return m
//!     fm NaN: Err(NotConverged { steps })
//! Err(NotConverged { steps: MAX_STEPS })
//! ```

use crate::error::Error;
use crate::float::Float;

/// The largest number of halvings. A bracket of positive normal `f64` values needs at most
/// about 1100; the bound is never reached for a valid bracket.
pub(crate) const MAX_STEPS: u32 = 2200;

/// The root of `f` in `[lo, hi]` by bisection, for `f(lo) < 0 < f(hi)` (crate-internal).
///
/// The caller orients `f` so that it is negative at `lo` and positive at `hi`. The result is
/// one of the two neighbouring floats around the sign change of `f` (the one with the smaller
/// `|f|`), or a point where `f` is exactly 0.
///
/// # Errors
///
/// `NotConverged` with `steps: 0` when `f(lo) < 0 < f(hi)` is false (and neither end is a
/// root), and `NotConverged` when `f` gives NaN inside the bracket.
pub(crate) fn bisect<T: Float, F: FnMut(T) -> T>(mut f: F, lo: T, hi: T) -> Result<T, Error> {
    let (mut a, mut b) = (lo, hi);
    let mut fa = f(a);
    let mut fb = f(b);
    if fa == T::ZERO {
        return Ok(a);
    }
    if fb == T::ZERO {
        return Ok(b);
    }
    let bracket = fa < T::ZERO && fb > T::ZERO;
    if !bracket {
        return Err(Error::NotConverged { steps: 0 });
    }
    for step in 0..MAX_STEPS {
        let m = a + (b - a) * T::HALF;
        if m <= a || m >= b {
            return Ok(if fa.abs() <= fb.abs() { a } else { b });
        }
        let fm = f(m);
        if fm < T::ZERO {
            a = m;
            fa = fm;
        } else if fm > T::ZERO {
            b = m;
            fb = fm;
        } else if fm == T::ZERO {
            return Ok(m);
        } else {
            return Err(Error::NotConverged { steps: step });
        }
    }
    Err(Error::NotConverged { steps: MAX_STEPS })
}

#[cfg(test)]
mod tests {
    use super::bisect;
    use crate::error::Error;
    use crate::float::Float;

    #[test]
    fn signed_zero_endpoints_return_before_the_bracket_check() {
        // Given either signed zero at an endpoint, when bisect runs, then only
        // the two endpoint evaluations occur and the exact endpoint bits survive.
        for zero in [0.0_f64, -0.0] {
            for root in [1.0_f64, 2.0] {
                let mut calls = 0_u32;
                let actual = bisect(
                    |x: f64| {
                        calls += 1;
                        if x.to_bits() == root.to_bits() {
                            zero
                        } else {
                            x - root
                        }
                    },
                    1.0,
                    2.0,
                );
                assert_eq!(actual.unwrap().to_bits(), root.to_bits());
                assert_eq!(calls, 2);
            }
        }
    }

    #[test]
    fn exact_root_at_midpoint_stops_after_three_evaluations() {
        // f(lo), f(hi) and f(mid): a zero at the midpoint ends the search at once.
        let mut calls = 0_u32;
        let r = bisect(
            |x: f64| {
                calls += 1;
                x - 2.0
            },
            1.0,
            3.0,
        );
        assert_eq!(r.unwrap().to_bits(), 2.0_f64.to_bits());
        assert_eq!(calls, 3);
    }

    #[test]
    fn root_at_the_end_needs_two_evaluations() {
        let mut calls = 0_u32;
        let r = bisect(
            |x: f64| {
                calls += 1;
                x - 1.0
            },
            1.0,
            3.0,
        );
        assert_eq!(r.unwrap().to_bits(), 1.0_f64.to_bits());
        assert_eq!(calls, 2);
    }

    #[test]
    fn finds_the_last_bit() {
        let r = bisect(|x: f64| x * x - 2.0, 1.0, 2.0).unwrap();
        assert!((r - core::f64::consts::SQRT_2).abs() <= f64::EPSILON);
        let r = bisect(|x: f32| x * x - 2.0, 0.0, 2.0).unwrap();
        assert!((r - core::f32::consts::SQRT_2).abs() <= f32::EPSILON);
        // The bracket ends are roots.
        assert_eq!(
            bisect(|x: f64| x - 1.0, 1.0, 3.0).unwrap().to_bits(),
            1.0_f64.to_bits()
        );
        assert_eq!(
            bisect(|x: f64| x - 3.0, 1.0, 3.0).unwrap().to_bits(),
            3.0_f64.to_bits()
        );
        // An exact root at the first midpoint.
        assert_eq!(
            bisect(|x: f64| x - 2.0, 1.0, 3.0).unwrap().to_bits(),
            2.0_f64.to_bits()
        );
        // A tiny root needs many halvings.
        let r = bisect(|x: f64| x - 1e-300, 0.0, 1.0).unwrap();
        assert!((r - 1e-300).abs() <= 1e-315);
    }

    #[test]
    fn no_bracket_and_nan_are_errors() {
        assert_eq!(
            bisect(|x: f64| x * x + 1.0, -1.0, 1.0),
            Err(Error::NotConverged { steps: 0 })
        );
        assert_eq!(
            bisect(|x: f32| 1.0 - x, 0.0, 2.0),
            Err(Error::NotConverged { steps: 0 })
        );
        let r = bisect(|x: f64| if x > 0.7 { f64::NAN } else { x - 0.9 }, 0.0, 1.0);
        assert!(matches!(r, Err(Error::NotConverged { .. })));
        assert!(bisect(|x: f64| x - 0.5, f64::NAN, 1.0).is_err());
        assert!(Float::is_nan(f64::NAN));
    }
}
