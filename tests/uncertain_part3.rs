//! Part 3 contracts: value bits, exact inputs and `near_limit` names for the ltb, torsional and
//! plate uncertain forms.
use ricemath_stability::{
    johnson, ltb, plate, torsional,
    uncertain::{Measured, UncertainError},
};

fn x(v: f64) -> Measured<f64> {
    Measured::exact(v)
}
fn m(v: f64, u: f64) -> Measured<f64> {
    Measured::new(v, u).unwrap()
}

#[test]
fn value_bits_equal_plain_and_exact_inputs_give_zero() {
    let r = ltb::ltb_moment_u(
        x(2e5),
        x(8e4),
        x(1e6),
        x(1e4),
        x(1e10),
        x(3000.0),
        x(1.0),
        x(1.0),
    )
    .unwrap();
    let p = ltb::ltb_moment::<f64>(2e5, 8e4, 1e6, 1e4, 1e10, 3000.0, 1.0, 1.0).unwrap();
    assert_eq!((r.value.to_bits(), r.std_dev), (p.to_bits(), 0.0));
    let r = ltb::ltb_length_u(x(2e5), x(8e4), x(1e6), x(1e4), x(1e10), x(1e8)).unwrap();
    let p = ltb::ltb_length::<f64>(2e5, 8e4, 1e6, 1e4, 1e10, 1e8).unwrap();
    assert_eq!((r.value.to_bits(), r.std_dev), (p.to_bits(), 0.0));
    for beta in [-50.0, 0.0, 50.0] {
        let r = ltb::ltb_moment_monosymmetric_u(
            x(2e5),
            x(8e4),
            x(1e6),
            x(1e4),
            x(1e10),
            x(beta),
            x(3000.0),
        )
        .unwrap();
        let p =
            ltb::ltb_moment_monosymmetric::<f64>(2e5, 8e4, 1e6, 1e4, 1e10, beta, 3000.0).unwrap();
        assert_eq!((r.value.to_bits(), r.std_dev), (p.to_bits(), 0.0));
    }
    let r =
        torsional::torsional_load_u(x(2e5), x(8e4), x(1e4), x(1e10), x(3000.0), x(50.0)).unwrap();
    let p = torsional::torsional_load::<f64>(2e5, 8e4, 1e4, 1e10, 3000.0, 50.0).unwrap();
    assert_eq!((r.value.to_bits(), r.std_dev), (p.to_bits(), 0.0));
    let r = plate::plate_critical_stress_u(x(4.0), x(2e5), x(0.3), x(10.0), x(200.0)).unwrap();
    let p = plate::plate_critical_stress::<f64>(4.0, 2e5, 0.3, 10.0, 200.0).unwrap();
    assert_eq!((r.value.to_bits(), r.std_dev), (p.to_bits(), 0.0));
}

#[test]
fn near_limit_names_the_input_and_nominal_errors_survive() {
    let r = ltb::ltb_moment_u(
        x(2e5),
        x(8e4),
        x(1e6),
        x(1e4),
        m(1.0, 1.0),
        x(3000.0),
        x(1.0),
        x(1.0),
    )
    .unwrap();
    assert_eq!(r.warning.unwrap().input, "cw");
    let r = ltb::ltb_length_u(x(2e5), x(8e4), m(1e6, 6e5), x(1e4), x(1e10), x(1e8)).unwrap();
    assert_eq!(r.warning.unwrap().input, "iy");
    let r = torsional::torsional_load_u(x(2e5), x(8e4), x(1e4), m(0.0, 1.0), x(3000.0), x(50.0))
        .unwrap();
    assert_eq!(r.warning.unwrap().input, "cw");
    let r =
        plate::plate_critical_stress_u(x(4.0), x(2e5), m(0.49, 0.01), x(10.0), x(200.0)).unwrap();
    assert_eq!(r.warning.unwrap().input, "nu");
    let r = plate::plate_critical_stress_u(x(4.0), x(2e5), x(0.3), m(1.0, 0.6), x(200.0)).unwrap();
    assert_eq!(r.warning.unwrap().input, "t");
    assert!(plate::plate_critical_stress_u(x(4.0), x(2e5), x(0.6), x(10.0), x(200.0)).is_err());
    assert!(matches!(
        torsional::torsional_load_propagate(
            [2e5, 8e4, 1e4, 1e10, 3000.0, 50.0],
            [-1.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            None
        ),
        Err(UncertainError::BadStdDev { input: "e" })
    ));
}

/// Fixed-seed standard deviation of `f` over normal inputs (independent).
fn monte_carlo(values: &[f64], deviations: &[f64], f: impl Fn(&[f64]) -> f64) -> f64 {
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    let mut uniform = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        f64::from(u32::try_from(state >> 32).unwrap_or(0)) / 4_294_967_296.0
    };
    let (mut sum, mut square, count) = (0.0, 0.0, 40_000_u32);
    for _ in 0..count {
        let sample: Vec<f64> = values
            .iter()
            .zip(deviations)
            .map(|(v, u)| {
                let (a, b) = (uniform().max(1e-300), uniform());
                v + u * (-2.0 * a.ln()).sqrt() * (2.0 * core::f64::consts::PI * b).cos()
            })
            .collect();
        let y = f(&sample);
        sum += y;
        square += y * y;
    }
    let n = f64::from(count);
    ((square - sum * sum / n) / (n - 1.0)).sqrt()
}

#[test]
fn remaining_functions_keep_value_bits_and_exact_inputs_give_zero() {
    let r = johnson::tangent_modulus_stress_u(x(2e5), x(250.0), x(10.0), x(50.0)).unwrap();
    let p = johnson::tangent_modulus_stress::<f64>(2e5, 250.0, 10.0, 50.0).unwrap();
    assert_eq!((r.value.to_bits(), r.std_dev), (p.to_bits(), 0.0));
    let r = plate::plate_k_compression_u(m(1.7, 0.0)).unwrap();
    let p = plate::plate_k_compression::<f64>(1.7).unwrap();
    assert_eq!(r.k.unwrap().value.to_bits(), p[0].to_bits());
    assert_eq!((r.m.unwrap().value, r.m.unwrap().std_dev), (p[1], 0.0));
    let r = plate::plate_k_biaxial_u(x(2.5), x(0.3)).unwrap();
    let p = plate::plate_k_biaxial::<f64>(2.5, 0.3).unwrap();
    assert_eq!(r.k.unwrap().value.to_bits(), p[0].to_bits());
    assert_eq!(r.k.unwrap().std_dev, 0.0);
    let r = plate::plate_k_compression_clamped_u(x(2.0)).unwrap();
    let p = plate::plate_k_compression_clamped::<f64>(2.0).unwrap();
    assert_eq!(r.k.unwrap().value.to_bits(), p[0].to_bits());
    let r = plate::plate_k_compression_free_edge_u(x(20.0), x(0.3)).unwrap();
    let p = plate::plate_k_compression_free_edge::<f64>(20.0, 0.3).unwrap();
    assert_eq!((r.value.to_bits(), r.std_dev), (p.to_bits(), 0.0));
    let r = torsional::flexural_torsional_symmetric_u(x(100.0), x(150.0), x(0.8)).unwrap();
    let p = torsional::flexural_torsional_symmetric::<f64>(100.0, 150.0, 0.8).unwrap();
    assert_eq!((r.value.to_bits(), r.std_dev), (p.to_bits(), 0.0));
    let r = torsional::flexural_torsional_load_u(
        x(100.0),
        x(150.0),
        x(200.0),
        x(10.0),
        x(5.0),
        x(50.0),
    )
    .unwrap();
    let p =
        torsional::flexural_torsional_load::<f64>(100.0, 150.0, 200.0, 10.0, 5.0, 50.0).unwrap();
    assert_eq!((r.value.to_bits(), r.std_dev), (p.to_bits(), 0.0));
}

#[test]
fn input_limits_name_the_input() {
    let r = johnson::tangent_modulus_stress_u(x(2e5), x(250.0), m(1.01, 0.01), x(50.0)).unwrap();
    assert_eq!(r.warning.unwrap().input, "n");
    let r = plate::plate_k_biaxial_u(x(2.5), m(1.99, 0.01)).unwrap();
    assert_eq!(r.k.unwrap().warning.unwrap().input, "phi");
    let r = plate::plate_k_compression_free_edge_u(x(20.0), m(0.49, 0.01)).unwrap();
    assert_eq!(r.warning.unwrap().input, "nu");
    let r = torsional::flexural_torsional_symmetric_u(x(100.0), x(150.0), m(0.99, 0.01)).unwrap();
    assert_eq!(r.warning.unwrap().input, "h");
    let r = torsional::flexural_torsional_load_u(
        x(100.0),
        x(150.0),
        x(200.0),
        m(49.0, 0.5),
        x(5.0),
        x(50.0),
    )
    .unwrap();
    assert_eq!(r.warning.unwrap().input, "r0");
    assert!(plate::plate_k_biaxial_u(x(2.5), x(2.5)).is_err());
    assert!(matches!(
        plate::plate_k_compression_propagate([1.7], [1.0], Some([[2.0]])),
        Err(UncertainError::BadCorrelation { .. })
    ));
}

#[test]
fn mode_crossing_is_a_corner_for_k_and_a_jump_for_m() {
    let cross = 2.0_f64.sqrt();
    let (u, a) = (0.02, cross + 0.01);
    for (name, r) in [
        (
            "compression",
            plate::plate_k_compression_u(m(a, u)).unwrap(),
        ),
        (
            "biaxial",
            plate::plate_k_biaxial_u(m(a, u), x(0.0)).unwrap(),
        ),
    ] {
        let k = r.k.unwrap();
        assert_eq!(k.warning.unwrap().input, "alpha", "{name}");
        assert!(r.m.is_err(), "{name}: m must be unavailable at a jump");
    }
    let r = plate::plate_k_compression_u(m(a, u)).unwrap();
    let mc = monte_carlo(&[a], &[u], |s| {
        plate::plate_k_compression::<f64>(s[0]).unwrap()[0]
    });
    assert!(
        r.k.unwrap().std_dev >= 0.99 * mc,
        "{} < {mc}",
        r.k.unwrap().std_dev
    );
    // Away from the crossing: no warning, and m is a constant with standard deviation 0.
    let r = plate::plate_k_compression_u(m(1.8, 0.01)).unwrap();
    assert!(r.k.unwrap().warning.is_none());
    assert_eq!(r.m.unwrap().std_dev, 0.0);
    // The clamped modes cross as well: the search over alpha finds a jump of m.
    let mut found = false;
    for step in 0..400 {
        let alpha = 1.0 + 0.005 * f64::from(step);
        let [_, m1] = plate::plate_k_compression_clamped::<f64>(alpha).unwrap();
        let [_, m2] = plate::plate_k_compression_clamped::<f64>(alpha + 0.005).unwrap();
        if m1.to_bits() != m2.to_bits() {
            let c = alpha + 0.0025;
            let r = plate::plate_k_compression_clamped_u(m(c, 0.02)).unwrap();
            assert!(r.m.is_err() && r.k.unwrap().warning.is_some());
            let mc = monte_carlo(&[c], &[0.02], |s| {
                plate::plate_k_compression_clamped::<f64>(s[0]).unwrap()[0]
            });
            assert!(r.k.unwrap().std_dev >= 0.99 * mc);
            found = true;
            break;
        }
    }
    assert!(found);
}

#[test]
fn torsional_corners_and_no_slope_points() {
    // h = 1: the result is min(py, pz) with a corner at py = pz.
    let r =
        torsional::flexural_torsional_symmetric_u(m(100.0, 1.0), m(100.5, 1.0), x(1.0)).unwrap();
    assert_eq!(r.warning.unwrap().input, "py");
    let mc = monte_carlo(&[100.0, 100.5], &[1.0, 1.0], |s| {
        torsional::flexural_torsional_symmetric::<f64>(s[0], s[1], 1.0).unwrap()
    });
    assert!(r.std_dev >= 0.99 * mc, "{} < {mc}", r.std_dev);
    // The slope in h is infinite at h = 1 where py = pz: unavailable when h has a deviation.
    let r = torsional::flexural_torsional_symmetric_u(x(100.0), x(100.0), m(1.0, 0.01));
    assert!(matches!(r, Err(UncertainError::Unavailable(_))));
    assert!(torsional::flexural_torsional_symmetric_u(x(100.0), x(100.0), x(1.0)).is_ok());
    // Decoupled modes: the smallest load, a corner at the tie.
    let r = torsional::flexural_torsional_load_u(
        m(100.0, 1.0),
        m(100.5, 1.0),
        x(200.0),
        x(0.0),
        x(0.0),
        x(50.0),
    )
    .unwrap();
    assert_eq!(r.warning.unwrap().input, "px");
    let mc = monte_carlo(&[100.0, 100.5], &[1.0, 1.0], |s| {
        torsional::flexural_torsional_load::<f64>(s[0], s[1], 200.0, 0.0, 0.0, 50.0).unwrap()
    });
    assert!(r.std_dev >= 0.99 * mc, "{} < {mc}", r.std_dev);
}
