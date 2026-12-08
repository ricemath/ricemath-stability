//! Probe.
use ricemath_stability::plate::plate_k_compression_free_edge as f;
#[test]
fn probe() {
    for nu in [0.3_f64, 0.5] {
        for i in 1..80 {
            let a = f64::from(i) * 0.01;
            if let Ok(k) = f(a, nu) {
                println!("{nu} {a} {k} {} {}", 1.0 / (a * a), (a + 1.0 / a).powi(2));
            }
        }
    }
}
