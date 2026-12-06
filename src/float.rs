//! The float trait of the crate: the operations that the functions need, for `f32` and `f64`.
//!
//! Design point D1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic goes through the crate `libm`, so
//! a function gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 1/2.
    const HALF: Self;
    /// The number pi.
    const PI: Self;
    /// pi / 2.
    const FRAC_PI_2: Self;
    /// A quiet NaN.
    const NAN: Self;
    /// Positive infinity.
    const INFINITY: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v`.
    fn from_f64(v: f64) -> Self;
    /// The value nearest to `v`.
    fn from_u32(v: u32) -> Self;
    /// The value as `f64` (exact).
    fn to_f64(self) -> f64;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// The smaller of two values (`other` when `self` is NaN).
    #[must_use]
    fn min(self, other: Self) -> Self;
    /// The larger of two values (`other` when `self` is NaN).
    #[must_use]
    fn max(self, other: Self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// `sqrt(self^2 + y^2)` without overflow or underflow of the squares (libm).
    #[must_use]
    fn hypot(self, y: Self) -> Self;
    /// The sine (libm).
    #[must_use]
    fn sin(self) -> Self;
    /// The cosine (libm).
    #[must_use]
    fn cos(self) -> Self;
    /// The tangent (libm).
    #[must_use]
    fn tan(self) -> Self;
    /// The largest whole number not greater than the value (libm).
    #[must_use]
    fn floor(self) -> Self;
    /// True for NaN.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
    fn is_finite(self) -> bool;
}

/// The `f32` nearest to `v` (ties to even), made with integer operations on the bit patterns:
/// the same bits as the `as` cast, without a lossy numeric cast.
fn f32_from_f64_bits(v: f64) -> f32 {
    let bits = v.to_bits();
    let sign = u32::try_from(bits >> 63).unwrap_or(0) << 31;
    let exp = u32::try_from((bits >> 52) & 0x7ff).unwrap_or(0);
    let frac = bits & ((1_u64 << 52) - 1);
    if exp == 0x7ff {
        // Infinity, or NaN with the quiet bit set and the top 22 payload bits kept.
        let payload = if frac == 0 {
            0
        } else {
            0x0040_0000 | u32::try_from(frac >> 29).unwrap_or(0)
        };
        return f32::from_bits(sign | 0x7f80_0000 | payload);
    }
    if exp == 0 {
        // Zero or an f64 subnormal: below half of the smallest f32 subnormal, so a signed zero.
        return f32::from_bits(sign);
    }
    // v = m * 2^(e - 52) with m of 53 bits and e the unbiased exponent.
    let m = (1_u64 << 52) | frac;
    let e = i64::from(exp) - 1023;
    if e >= 128 {
        return f32::from_bits(sign | 0x7f80_0000);
    }
    // f32 keeps 24 bits of m (shift 29); a subnormal result drops one more bit per step below 2^-126.
    let (base, shift) = if e >= -126 {
        (u64::try_from(e + 126).unwrap_or(0) << 23, 29_u32)
    } else {
        (0, u32::try_from(29 + (-126 - e)).unwrap_or(64))
    };
    if shift >= 64 {
        return f32::from_bits(sign);
    }
    let mut q = m >> shift;
    let rem = m & ((1_u64 << shift) - 1);
    let half = 1_u64 << (shift - 1);
    if rem > half || (rem == half && q & 1 == 1) {
        q += 1;
    }
    // A carry out of the significand moves into the exponent field, up to infinity.
    f32::from_bits(sign | u32::try_from(base + q).unwrap_or(0x7f80_0000))
}

fn f64_to_f32(v: f64) -> f32 {
    f32_from_f64_bits(v)
}

fn f64_to_f64(v: f64) -> f64 {
    v
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $from:path, $to:path, $sqrt:path, $sin:path, $cos:path, $tan:path, $floor:path, $hypot:path, $pi:expr, $half_pi:expr) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TWO: Self = 2.0;
            const HALF: Self = 0.5;
            const PI: Self = $pi;
            const FRAC_PI_2: Self = $half_pi;
            const NAN: Self = <$t>::NAN;
            const INFINITY: Self = <$t>::INFINITY;
            const EPSILON: Self = <$t>::EPSILON;
            const MAX: Self = <$t>::MAX;
            const MIN_POSITIVE: Self = <$t>::MIN_POSITIVE;
            const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

            #[inline]
            fn from_f64(v: f64) -> Self {
                $from(v)
            }
            #[inline]
            fn from_u32(v: u32) -> Self {
                $from(f64::from(v))
            }
            #[inline]
            fn to_f64(self) -> f64 {
                $to(self)
            }
            #[inline]
            fn abs(self) -> Self {
                <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
            }
            #[inline]
            fn min(self, other: Self) -> Self {
                if self < other { self } else { other }
            }
            #[inline]
            fn max(self, other: Self) -> Self {
                if self > other { self } else { other }
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn hypot(self, y: Self) -> Self {
                $hypot(self, y)
            }
            #[inline]
            fn sin(self) -> Self {
                $sin(self)
            }
            #[inline]
            fn cos(self) -> Self {
                $cos(self)
            }
            #[inline]
            fn tan(self) -> Self {
                $tan(self)
            }
            #[inline]
            fn floor(self) -> Self {
                $floor(self)
            }
            #[inline]
            fn is_nan(self) -> bool {
                <$t>::is_nan(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
        }
    };
}

impl_float!(
    f32,
    u32,
    f64_to_f32,
    f64::from,
    libm::sqrtf,
    libm::sinf,
    libm::cosf,
    libm::tanf,
    libm::floorf,
    libm::hypotf,
    core::f32::consts::PI,
    core::f32::consts::FRAC_PI_2
);
impl_float!(
    f64,
    u64,
    f64_to_f64,
    f64_to_f64,
    libm::sqrt,
    libm::sin,
    libm::cos,
    libm::tan,
    libm::floor,
    libm::hypot,
    core::f64::consts::PI,
    core::f64::consts::FRAC_PI_2
);

#[cfg(test)]
mod tests {
    use super::Float;

    #[test]
    fn libm_functions_are_used() {
        assert_eq!(Float::sqrt(4.0_f64).to_bits(), 2.0_f64.to_bits());
        assert_eq!(Float::sqrt(9.0_f32).to_bits(), 3.0_f32.to_bits());
        assert_eq!(Float::tan(0.0_f64).to_bits(), 0.0_f64.to_bits());
        assert_eq!(Float::hypot(3.0_f32, 4.0).to_bits(), 5.0_f32.to_bits());
        assert_eq!(Float::tan(0.0_f32).to_bits(), 0.0_f32.to_bits());
        assert_eq!(Float::floor(2.75_f64).to_bits(), 2.0_f64.to_bits());
        assert_eq!(Float::floor(-0.5_f32).to_bits(), (-1.0_f32).to_bits());
        assert_eq!(
            <f64 as Float>::FRAC_PI_2.to_bits(),
            (0.5 * core::f64::consts::PI).to_bits()
        );
        assert_eq!(
            <f32 as Float>::PI.to_bits(),
            core::f32::consts::PI.to_bits()
        );
        assert_eq!(Float::sin(0.0_f64).to_bits(), 0.0_f64.to_bits());
        assert_eq!(Float::cos(0.0_f32).to_bits(), 1.0_f32.to_bits());
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert_eq!(Float::abs(-2.5_f32).to_bits(), 2.5_f32.to_bits());
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert_eq!(<f32 as Float>::from_f64(0.1).to_bits(), 0.1_f32.to_bits());
        assert_eq!(
            <f32 as Float>::from_u32(16_777_217).to_bits(),
            16_777_216.0_f32.to_bits()
        );
        assert_eq!(Float::to_f64(0.5_f32).to_bits(), 0.5_f64.to_bits());
        assert!(Float::is_nan(<f32 as Float>::NAN));
        assert!(!Float::is_finite(<f64 as Float>::INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert_eq!(
            (<f64 as Float>::TWO * <f64 as Float>::HALF).to_bits(),
            1.0_f64.to_bits()
        );
        assert_eq!(<f32 as Float>::MAX.to_bits(), f32::MAX.to_bits());
        assert_eq!(
            <f64 as Float>::MIN_POSITIVE.to_bits(),
            f64::MIN_POSITIVE.to_bits()
        );
        assert_eq!(<f64 as Float>::EPSILON.to_bits(), f64::EPSILON.to_bits());
        assert_eq!(Float::min(1.0_f64, 2.0).to_bits(), 1.0_f64.to_bits());
        assert_eq!(Float::max(1.0_f32, 2.0).to_bits(), 2.0_f32.to_bits());
        assert_eq!(<f64 as Float>::ZERO.to_bits(), 0);
        assert_eq!(<f32 as Float>::ONE.to_bits(), 1.0_f32.to_bits());
    }

    #[test]
    fn from_f64_f32_matches_the_hardware_rounding() {
        let mut x: u64 = 0x9e37_79b9_7f4a_7c15;
        for e in [
            0_u64, 1, 2, 800, 896, 897, 898, 920, 950, 969, 970, 971, 1000, 1023, 1150, 1151, 1152,
            1500, 2046, 2047,
        ] {
            for f in [
                0_u64,
                1,
                0x1f_ffff_ffff,
                0x2000_0000,
                0x1fff_ffff,
                0x2000_0001,
                0xf_ffff_ffff_ffff,
                0xf_ffff_e000_0000,
                1 << 51,
            ] {
                for s in [0_u64, 1] {
                    check_rounding((s << 63) | (e << 52) | f);
                }
            }
        }
        for _ in 0..200_000 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            check_rounding(x);
        }
    }

    fn check_rounding(b: u64) {
        {
            let v = f64::from_bits(b);
            let got = <f32 as Float>::from_f64(v);
            if v.is_nan() {
                assert!(got.is_nan(), "{b:#x}");
                return;
            }
            assert!(got.is_sign_negative() == v.is_sign_negative(), "{b:#x}");
            if v.is_infinite() || v.abs() >= 3.402_823_567_797_336_6e38 {
                // At or above the midpoint between f32::MAX and 2^128 the result is infinity.
                assert!(got.is_infinite(), "{b:#x}");
                return;
            }
            assert!(got.is_finite(), "{b:#x}");
            // Nearest: no f32 neighbour is closer to v; on a tie the significand is even.
            let d = (v - f64::from(got)).abs();
            for n in [got, next_up(got), next_down(got)] {
                let dn = (v - f64::from(n)).abs();
                assert!(d <= dn, "{b:#x}");
                if n.to_bits() != got.to_bits() && d.to_bits() == dn.to_bits() {
                    assert!(got.to_bits() & 1 == 0, "{b:#x}");
                }
            }
        }
    }

    fn next_up(x: f32) -> f32 {
        let b = x.to_bits();
        if b << 1 == 0 {
            f32::from_bits(1)
        } else if x.is_sign_positive() {
            f32::from_bits(b + 1)
        } else {
            f32::from_bits(b - 1)
        }
    }

    fn next_down(x: f32) -> f32 {
        -next_up(-x)
    }
}
