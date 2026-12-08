//! Probe.
use ricemath_stability::plate::plate_k_compression_free_edge as f;
#[test]
fn probe() {
    for i in 0..400_u32 {
        let a = 10f64.powf(-3.0 - f64::from(i) * 0.016);
        println!("P64 {a:e} {:?}", f(a, 0.0));
        let a = a as f32;
        println!("P32 {a:e} {:?}", f(a, 0.0));
    }
}
