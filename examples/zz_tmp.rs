use ricemath_stability::{euler::euler_load_u, euler_load, uncertain::Measured};
fn main() {
    println!("{}", euler_load(200_000.0_f64, 8.0, 4.0).unwrap());
    let l = euler_load_u(
        Measured::new(200_000.0_f64, 20.0).unwrap(),
        Measured::new(8.0, 0.0008).unwrap(),
        Measured::new(4.0, 0.0004).unwrap(),
    )
    .unwrap();
    println!("{} +/- {} {:?}", l.value, l.std_dev, l.warning);
    let l = euler_load_u(
        Measured::new(200_000.0_f64, 20.0).unwrap(),
        Measured::new(8.0, 0.0008).unwrap(),
        Measured::new(4.0, 2.0).unwrap(),
    )
    .unwrap();
    println!("{}", l);
    let l = euler_load_u(
        Measured::new(200_000.0_f64, 20.0).unwrap(),
        Measured::new(8.0, 0.0008).unwrap(),
        Measured::new(4.0, 2.5).unwrap(),
    );
    println!("{:?}", l);
}
