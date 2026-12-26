//! The float trait of the crate: the operations that the functions need, for `f32` and `f64`.
//!
//! Design point D1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic goes through the crate `libm`, so
//! a function gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

pub(crate) mod private {
    use crate::batch::Op;

    pub trait Sealed: Sized {
        /// Writes the raw result of `op` for each lane to `out` with the SIMD kernel. Gives
        /// `false` and writes nothing when the kernel is not in use.
        fn vector(op: Op, a: &[Self], b: &[Self], c: &[Self], out: &mut [Self]) -> bool;
    }
    impl Sealed for f32 {
        fn vector(op: Op, a: &[f32], b: &[f32], c: &[f32], out: &mut [f32]) -> bool {
            crate::simd::vector_f32(op, a, b, c, out)
        }
    }
    impl Sealed for f64 {
        fn vector(op: Op, a: &[f64], b: &[f64], c: &[f64], out: &mut [f64]) -> bool {
            crate::simd::vector_f64(op, a, b, c, out)
        }
    }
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
    + num_core::measured::MeasuredFloat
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

fn f64_to_f64(v: f64) -> f64 {
    v
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "the rounding of f64 to the nearest f32 is the purpose of this function"
)]
fn f64_to_f32(v: f64) -> f32 {
    v as f32
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $from:path, $arg:ident, $from_f64:block, $to:path, $sqrt:path, $sin:path, $cos:path, $tan:path, $floor:path, $hypot:path, $pi:expr, $half_pi:expr) => {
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
            fn from_f64($arg: f64) -> Self $from_f64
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
    v,
    { f64_to_f32(v) },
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
    v,
    { v },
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
        for bits in [
            0x0000_0000_0000_0000,
            0x8000_0000_0000_0000,
            0x3690_0000_0000_0000,
            0x36a0_0000_0000_0000,
            0x36a8_0000_0000_0000,
            0x36b0_0000_0000_0000,
            0x380f_ffff_ffff_ffff,
            0x3810_0000_0000_0000,
            0x47ef_ffff_e000_0000,
            0x47ef_ffff_f000_0000,
            0x47f0_0000_0000_0000,
            0x7ff0_0000_0000_0000,
            0xfff0_0000_0000_0000,
            0x7ff8_0000_0000_0000,
            0xfff8_0000_0000_0000,
        ] {
            check_rounding(bits);
        }
        for exponent in [
            0_u64, 1, 2, 800, 896, 897, 898, 920, 950, 969, 970, 971, 1000, 1023, 1150, 1151, 1152,
            1500, 2046, 2047,
        ] {
            for fraction in [
                0_u64,
                1,
                0x1f_ffff_ffff,
                0x2000_0000,
                0x1fff_ffff,
                0x2000_0001,
            ] {
                for sign in [0_u64, 1] {
                    check_rounding((sign << 63) | (exponent << 52) | fraction);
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

    #[test]
    fn nan_input_gives_nan_and_negative_zero_keeps_its_sign() {
        // IEEE 754 leaves the sign and payload of a NaN from a conversion open:
        // RISC-V gives 0x7fc00000 and x86-64 gives 0xffc00000 for the same input.
        for b in [
            0xfff0_0000_0000_0001_u64,
            0x7ff0_0000_0000_0001,
            0xffff_ffff_ffff_ffff,
        ] {
            let actual = <f32 as Float>::from_f64(f64::from_bits(b));
            assert!(actual.is_nan(), "{b:#x}");
        }
        let negative_zero = <f32 as Float>::from_f64(-0.0);
        assert_eq!(negative_zero.to_bits(), (-0.0_f32).to_bits());
        assert_eq!(negative_zero.to_bits() >> 31, 1);
    }

    fn check_rounding(b: u64) {
        let value = f64::from_bits(b);
        let actual = <f32 as Float>::from_f64(value);
        if value.is_nan() {
            // The sign and payload of a NaN are not fixed by IEEE 754: assert only the NaN.
            assert!(actual.is_nan(), "{b:#x}");
        } else {
            let expected = super::f64_to_f32(value);
            assert_eq!(actual.to_bits(), expected.to_bits(), "{b:#x}");
        }
    }
}
