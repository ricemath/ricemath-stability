//! probe
use ricemath_stability::plate::{plate_k_compression_clamped, plate_k_compression_free_edge};
#[test]
fn probe() {
    let mut s = String::new();
    for i in 0..4000_u32 {
        let a = 1000.0 + f64::from(i) * 0.37;
        let r = plate_k_compression_clamped(a);
        let r32 = plate_k_compression_clamped(a as f32);
        s += &format!("{a} {:?} {:?}\n", r.map(|v| (v[0].to_bits(), v[1])), r32.map(|v| (v[0].to_bits(), v[1])));
    }
    for i in 1..400_u32 { for j in 0..=10_u32 {
        let a = f64::from(i) * 0.01; let nu = f64::from(j) * 0.05;
        s += &format!("{a} {nu} {:?} {:?}\n", plate_k_compression_free_edge(a, nu).map(f64::to_bits), plate_k_compression_free_edge(a as f32, nu as f32).map(f32::to_bits));
    }}
    std::fs::write(std::env::var("PROBE_OUT").unwrap(), s).unwrap();
}
