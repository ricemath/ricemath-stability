//! Exploration.
use ricemath_stability::euler::{euler_load_foundation, stepped_column_factor};
use ricemath_stability::plate::{plate_k_compression_clamped, plate_k_compression_free_edge};

#[test]
fn explore() {
    for a in [0.2_f64, 0.4, 0.6, 0.8, 1.0, 1.2, 1.5, 2.0, 3.0, 5.0, 10.0, 20.0, 100.0] {
        println!("free {a} {:?} {:?}", plate_k_compression_free_edge(a, 0.3), plate_k_compression_free_edge(a, 0.0));
    }
    println!("tiny {:?}", plate_k_compression_clamped(9.2e-155_f64));
    for a in [1.0_f64, 3.0, 50.0, 1000.0, 1e6, 1e9] {
        println!("clamped {a} {:?}", plate_k_compression_clamped(a));
    }
    let pi = core::f64::consts::PI;
    println!("f {:?}", euler_load_foundation(1.0_f64, 1.0, pi, 4.0));
    println!("f {:?}", euler_load_foundation(1.0_f64, 1.0, pi, 16.0));
    println!("f {:?}", euler_load_foundation(1.0_f64, 1.0, pi, 70.7281));
    let ei = 1.0_f64;
    println!("s {:?}", stepped_column_factor(ei, 1.0, 1.0, 3.0, 1.0, 2.5, 3.0));
    println!("s {:?}", stepped_column_factor(ei, 2.0, 1.0, 2.0, 5.0, 2.5, 5.0));
    println!("pi2/9 {:?}", pi * pi / 9.0);
}
