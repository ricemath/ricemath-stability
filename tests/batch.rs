//! Tests of the batch functions: each lane has the bits or the error of the scalar function.

mod common;

use common::Case;
use ricemath_stability::{
    BatchError, Error, Float, batch_force_scalar, batch_kernel, euler_load, euler_load_batch,
    euler_slenderness, euler_slenderness_batch, euler_stress, euler_stress_batch,
};

fn same<T: Float>(a: Result<T, Error>, b: Result<T, Error>) -> bool {
    match (a, b) {
        (Ok(x), Ok(y)) => x.to_f64().to_bits() == y.to_f64().to_bits(),
        (x, y) => x == y,
    }
}

/// Each fixture fills vectors and a tail, compared with the scalar function.
fn rows<T: Float>(c: &Case, name: &str) -> Result<Vec<T>, Error> {
    let mut out = [Ok(T::ZERO); 9];
    let (a, b): (T, T) = (c.arg(0), c.arg(1));
    let scalar = match name {
        "euler_stress" => {
            euler_stress_batch(&[a; 9], &[b; 9], &mut out).unwrap();
            euler_stress(a, b)
        }
        "euler_slenderness" => {
            euler_slenderness_batch(&[a; 9], &[b; 9], &mut out).unwrap();
            euler_slenderness(a, b)
        }
        _ => {
            let l: T = c.arg(2);
            euler_load_batch(&[a; 9], &[b; 9], &[l; 9], &mut out).unwrap();
            euler_load(a, b, l)
        }
    };
    assert!(out.iter().all(|&r| same(r, scalar)));
    Ok(vec![scalar?])
}

#[test]
fn fixture_rows_match_scalar() {
    for name in ["euler_load", "euler_stress", "euler_slenderness"] {
        common::replay::<f64, _>(name, "-", |c| rows::<f64>(c, name));
        common::replay::<f32, _>(name, "-", |c| rows::<f32>(c, name));
    }
}

fn check<T: Float>(n: usize) {
    let mk = |k: usize, s: f64| T::from_f64(1.0 + f64::from(u8::try_from(k % 17).unwrap_or(0)) * s);
    let mut e: Vec<T> = (0..n).map(|k| mk(k, 1000.0)).collect();
    let i: Vec<T> = (0..n).map(|k| mk(k, 3.0)).collect();
    let mut l: Vec<T> = (0..n).map(|k| mk(k, 0.5)).collect();
    if n > 2 {
        e[0] = T::NAN;
        e[1] = T::INFINITY;
        l[2] = T::from_f64(-1.0);
    }
    let mut out = vec![Ok(T::ZERO); n];
    let all = |out: &[Result<T, Error>], f: &dyn Fn(usize) -> Result<T, Error>| {
        assert!(out.iter().enumerate().all(|(k, r)| same(*r, f(k))));
    };
    euler_load_batch(&e, &i, &l, &mut out).unwrap();
    all(&out, &|k| euler_load(e[k], i[k], l[k]));
    euler_stress_batch(&e, &l, &mut out).unwrap();
    all(&out, &|k| euler_stress(e[k], l[k]));
    euler_slenderness_batch(&e, &i, &mut out).unwrap();
    all(&out, &|k| euler_slenderness(e[k], i[k]));
}

#[test]
fn lane_counts() {
    for n in [0, 1, 2, 3, 4, 5, 63, 64, 65, 200] {
        check::<f64>(n);
        check::<f32>(n);
    }
}

/// Both kernels give the bits of the scalar functions (the only test that sets the hook).
#[test]
fn both_kernels_equal_bits() {
    let fast = batch_kernel();
    assert!(["scalar", "avx2", "neon"].contains(&fast));
    #[cfg(all(feature = "simd", target_arch = "aarch64"))]
    assert_eq!(fast, "neon");
    batch_force_scalar(true);
    assert_eq!(batch_kernel(), "scalar");
    for n in [0, 1, 5, 9, 64, 67, 130] {
        check::<f64>(n);
        check::<f32>(n);
    }
    extremes::<f64>();
    extremes::<f32>();
    batch_force_scalar(false);
    assert_eq!(batch_kernel(), fast);
    for n in [0, 1, 5, 9, 64, 67, 130] {
        check::<f64>(n);
        check::<f32>(n);
    }
    extremes::<f64>();
    extremes::<f32>();
}

fn extremes<T: Float>() {
    let values = [
        T::ZERO,
        -T::ZERO,
        -T::ONE,
        T::NAN,
        T::INFINITY,
        T::MAX,
        T::MIN_POSITIVE,
        T::MIN_POSITIVE * T::EPSILON,
        T::ONE,
        T::TWO,
        T::PI,
        T::from_f64(1e-15),
        T::from_f64(1e15),
    ];
    for &a in &values {
        for &b in &values {
            let e = [a; 9];
            let i = [b; 9];
            let mut out = [Ok(T::ZERO); 9];
            for &c in &values {
                euler_load_batch(&e, &i, &[c; 9], &mut out).unwrap();
                assert!(out.iter().all(|&r| same(r, euler_load(a, b, c))));
            }
            euler_stress_batch(&e, &i, &mut out).unwrap();
            assert!(out.iter().all(|&r| same(r, euler_stress(a, b))));
            euler_slenderness_batch(&e, &i, &mut out).unwrap();
            assert!(out.iter().all(|&r| same(r, euler_slenderness(a, b))));
        }
    }
}

#[test]
fn length_errors_write_nothing() {
    let mark = Err(Error::NotFinite);
    let mut out = [mark; 3];
    let bad = Err(BatchError::LengthMismatch {
        expected: 3,
        found: 2,
    });
    assert_eq!(
        euler_load_batch(&[1.0; 3], &[1.0; 3], &[1.0; 2], &mut out),
        bad
    );
    assert_eq!(
        euler_load_batch(&[1.0; 3], &[1.0; 2], &[1.0; 3], &mut out),
        bad
    );
    assert_eq!(euler_stress_batch(&[1.0; 3], &[1.0; 2], &mut out), bad);
    assert_eq!(euler_slenderness_batch(&[1.0; 3], &[1.0; 2], &mut out), bad);
    assert!(euler_stress_batch(&[1.0_f64; 3], &[1.0; 3], &mut out[..2]).is_err());
    assert!(out.iter().all(|r| *r == mark));
}
