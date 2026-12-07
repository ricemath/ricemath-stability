//! Exploration (temporary).
use ricemath_stability::plate::{plate_k_compression_clamped, plate_k_compression_free_edge};
use std::fmt::Write as _;

#[test]
fn explore() {
    let mut s = String::new();
    let mut a = 1075.0_f32;
    while a < 3.0e6 {
        let r = plate_k_compression_clamped(a);
        writeln!(s, "c32 {a} {r:?}").unwrap();
        a *= 1.013;
    }
    let mut a = 1075.0_f64;
    while a < 3.0e9 {
        let r = plate_k_compression_clamped(a);
        writeln!(s, "c64 {a} {r:?}").unwrap();
        a *= 1.05;
    }
    for i in 1..=400_u32 {
        let a = f64::from(i) * 0.05;
        for j in 0..=10_u32 {
            let nu = f64::from(j) * 0.05;
            let r = plate_k_compression_free_edge(a, nu);
            let r32 = plate_k_compression_free_edge(a as f32, nu as f32);
            writeln!(s, "f {a} {nu} {r:?} {r32:?}").unwrap();
        }
    }
    for a in [1e-3_f64, 1e-2, 1e2, 1e3, 1e4, 1e6] {
        for nu in [0.0, 0.3, 0.5] {
            writeln!(s, "fx {a} {nu} {:?}", plate_k_compression_free_edge(a, nu)).unwrap();
        }
    }
    std::fs::write("target/explore.txt", s).unwrap();
}
