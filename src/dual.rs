//! A private value-with-one-derivative type used by the `_u` forms of the beam-column
//! amplification functions. Every operation applies the exact chain rule in `f64`.
//! No comparison is made on a `Dual`: branches are chosen on plain values before it is used.
use core::ops::{Add, Div, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug)]
pub(crate) struct Dual {
    pub(crate) v: f64,
    pub(crate) d: f64,
}
impl Dual {
    pub(crate) fn var(v: f64) -> Self {
        Self { v, d: 1.0 }
    }
    pub(crate) fn con(v: f64) -> Self {
        Self { v, d: 0.0 }
    }
    pub(crate) fn scale(self, k: f64) -> Self {
        Self {
            v: self.v * k,
            d: self.d * k,
        }
    }
    pub(crate) fn sqrt(self) -> Self {
        let r = libm::sqrt(self.v);
        Self {
            v: r,
            d: self.d / (2.0 * r),
        }
    }
    /// Applies a function given as (value, derivative) at `self.v`.
    pub(crate) fn lift(self, f: (f64, f64)) -> Self {
        Self {
            v: f.0,
            d: f.1 * self.d,
        }
    }
}
impl Add for Dual {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self {
            v: self.v + o.v,
            d: self.d + o.d,
        }
    }
}
impl Sub for Dual {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self {
            v: self.v - o.v,
            d: self.d - o.d,
        }
    }
}
impl Mul for Dual {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        Self {
            v: self.v * o.v,
            d: self.d * o.v + self.v * o.d,
        }
    }
}
impl Div for Dual {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        Self {
            v: self.v / o.v,
            d: (self.d * o.v - self.v * o.d) / (o.v * o.v),
        }
    }
}
impl Neg for Dual {
    type Output = Self;
    fn neg(self) -> Self {
        Self {
            v: -self.v,
            d: -self.d,
        }
    }
}

fn factorial(n: i32) -> f64 {
    (1..=n).fold(1.0, |a, k| a * f64::from(k))
}
/// `sum_{k >= k0} c(k) z^(k - k0)` and its derivative in `z`, from the convergent power series.
fn series(z: f64, k0: i32, c: impl Fn(i32) -> f64) -> (f64, f64) {
    let (mut sum, mut diff, mut power, mut lower) = (0.0, 0.0, 1.0, 0.0);
    for k in k0..k0 + 40 {
        let ck = c(k);
        sum += ck * power;
        diff += ck * f64::from(k - k0) * lower;
        lower = power;
        power *= z;
    }
    (sum, diff)
}
fn sign(k: i32) -> f64 {
    if k % 2 == 0 { 1.0 } else { -1.0 }
}
/// `sin(u) / u` as a function of `z = u^2`, with its derivative.
pub(crate) fn sinc(z: f64) -> (f64, f64) {
    series(z, 0, |k| sign(k) / factorial(2 * k + 1))
}
/// `cos(u)` as a function of `z = u^2`, with its derivative.
pub(crate) fn cosine(z: f64) -> (f64, f64) {
    series(z, 0, |k| sign(k) / factorial(2 * k))
}
/// `(1 - sin(u) / u) / u^2`, with its derivative in `z`.
pub(crate) fn rest_sinc(z: f64) -> (f64, f64) {
    series(z, 1, |k| -sign(k) / factorial(2 * k + 1))
}
/// `(sin(u) / u - cos(u)) / u^2`, with its derivative in `z`.
pub(crate) fn sinc_minus_cos(z: f64) -> (f64, f64) {
    series(z, 1, |k| -sign(k) * f64::from(2 * k) / factorial(2 * k + 1))
}
pub(crate) fn sinc_d(z: Dual) -> Dual {
    z.lift(sinc(z.v))
}
pub(crate) fn cos_d(z: Dual) -> Dual {
    z.lift(cosine(z.v))
}
pub(crate) fn rest_sinc_d(z: Dual) -> Dual {
    z.lift(rest_sinc(z.v))
}
pub(crate) fn sinc_minus_cos_d(z: Dual) -> Dual {
    z.lift(sinc_minus_cos(z.v))
}
