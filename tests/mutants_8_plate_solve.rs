//! Probe.
use ricemath_stability::plate::plate_k_compression_clamped as f;
#[test]
fn probe() {
    let mut a = 1060.0_f32;
    let (mut n, mut hash) = (0_u64, 0_u64);
    while a < 1085.0 {
        let span = (a / 0.7).floor();
        if (a / 0.6).floor() + 1.0 - span == 256.0 {
            let [k, m] = f(a).unwrap();
            n += 1;
            hash = hash.wrapping_mul(1_000_003) ^ u64::from(k.to_bits());
            hash = hash.wrapping_mul(1_000_003) ^ u64::from(m.to_bits());
        }
        a = a.next_up();
    }
    println!("P {n} {hash}");
}
