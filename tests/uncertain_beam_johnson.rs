//! Bits, exact inputs, warnings, corners and unavailable outputs of the `_u` forms of the
//! beam-column and Johnson functions.
use ricemath_stability::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_stability::{beamcolumn as b, johnson as j};

fn m(v: f64, u: f64) -> Measured<f64> {
    Measured::new(v, u).unwrap()
}
fn ex(v: f64) -> Measured<f64> {
    Measured::exact(v)
}

#[test]
fn value_bits_equal_plain_and_exact_inputs_give_zero() {
    for p in [0.0, 0.05, 0.4, 0.9] {
        let r = b::amplification_uniform_load_u(m(p, 0.01)).unwrap();
        assert_eq!(
            r.value.to_bits(),
            b::amplification_uniform_load(p).unwrap().to_bits()
        );
        let r = b::deflection_amplification_point_load_u(m(p, 0.01)).unwrap();
        assert_eq!(
            r.value.to_bits(),
            b::deflection_amplification_point_load(p).unwrap().to_bits()
        );
        assert_eq!(
            b::amplification_fixed_uniform_end_u(ex(p)).unwrap().std_dev,
            0.0
        );
        assert_eq!(
            b::amplification_end_moments_u(ex(p), ex(0.3))
                .unwrap()
                .std_dev,
            0.0
        );
    }
    let r = j::johnson_stress_u(m(250.0, 1.0), m(200_000.0, 100.0), m(50.0, 1.0)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        j::johnson_stress(250.0_f64, 200_000.0, 50.0)
            .unwrap()
            .to_bits()
    );
    assert_eq!(
        j::rankine_stress_u(ex(250.0), ex(2e5), ex(50.0))
            .unwrap()
            .std_dev,
        0.0
    );
    assert_eq!(
        j::johnson_transition_u(ex(250.0), ex(2e5)).unwrap().std_dev,
        0.0
    );
    assert_eq!(
        j::tangent_modulus_u(ex(2e5), ex(250.0), ex(5.0), ex(100.0))
            .unwrap()
            .std_dev,
        0.0
    );
    let f = b::amplification_point_load_u(Measured::new(0.25_f32, 0.01).unwrap()).unwrap();
    assert_eq!(
        f.value.to_bits(),
        b::amplification_point_load(0.25_f32).unwrap().to_bits()
    );
}

#[test]
fn near_limit_names_the_input() {
    let w = b::amplification_uniform_load_u(m(0.99, 0.01))
        .unwrap()
        .warning
        .unwrap();
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "p"));
    assert_eq!(
        b::amplification_fixed_point_load_u(m(0.01, 0.01))
            .unwrap()
            .warning
            .unwrap()
            .input,
        "p"
    );
    assert_eq!(
        b::amplification_end_moments_u(m(0.5, 0.0), m(0.995, 0.01))
            .unwrap()
            .warning
            .unwrap()
            .input,
        "beta"
    );
    assert_eq!(
        j::rankine_stress_u(m(250.0, 1.0), m(2e5, 1.0), m(1.0, 1.0))
            .unwrap()
            .warning
            .unwrap()
            .input,
        "slenderness"
    );
    assert_eq!(
        j::johnson_transition_u(m(250.0, 200.0), ex(2e5))
            .unwrap()
            .warning
            .unwrap()
            .input,
        "yield_stress"
    );
    assert_eq!(
        j::tangent_modulus_u(ex(2e5), ex(250.0), m(1.5, 0.3), ex(100.0))
            .unwrap()
            .warning
            .unwrap()
            .input,
        "n"
    );
    // A nominal value outside the range is an error, as in the plain call.
    assert!(matches!(
        b::amplification_point_load_u(m(1.0, 0.0)),
        Err(UncertainError::Plain(_))
    ));
}

fn normal(seed: &mut u64) -> f64 {
    (0..12)
        .map(|_| {
            *seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            f64::from(u32::try_from(*seed >> 32).unwrap()) / 4_294_967_296.0
        })
        .sum::<f64>()
        - 6.0
}
fn monte_carlo<const N: usize>(
    x: [f64; N],
    u: [f64; N],
    linked: bool,
    call: impl Fn([f64; N]) -> f64,
) -> f64 {
    let (mut seed, mut mean, mut sum) = (5_u64, 0.0, 0.0);
    for count in 1..=4000 {
        let shared = normal(&mut seed);
        let s: [f64; N] =
            core::array::from_fn(|i| x[i] + u[i] * if linked { shared } else { normal(&mut seed) });
        let v = call(s);
        let d = v - mean;
        mean += d / f64::from(count);
        sum += d * (v - mean);
    }
    (sum / 3999.0).sqrt()
}

#[test]
fn johnson_corner_is_not_below_monte_carlo() {
    let lt = core::f64::consts::PI * (2.0 * 2e5_f64 / 250.0).sqrt();
    for (linked, offset) in [(false, 0.0), (false, 1.0), (true, -1.5), (true, 0.0)] {
        let x = [250.0, 2e5, lt + offset];
        let u = [2.0, 2000.0, 1.5];
        let r = j::johnson_stress_propagate(x, u, linked.then_some([[1.0; 3]; 3])).unwrap();
        assert_eq!(r.output.warning.unwrap().input, "slenderness");
        let mc = monte_carlo(x, u, linked, |[sy, e, l]| {
            j::johnson_stress(sy, e, l).unwrap()
        });
        assert!(r.output.std_dev >= 0.99 * mc, "{} < {mc}", r.output.std_dev);
    }
    // Far from the corner there is no seam warning.
    assert!(
        j::johnson_stress_u(m(250.0, 1.0), m(2e5, 100.0), m(50.0, 1.0))
            .unwrap()
            .warning
            .is_none()
    );
}

#[test]
fn end_moments_corner_is_not_below_monte_carlo() {
    let beta = 0.2_f64;
    let p = (beta.acos() / core::f64::consts::PI).powi(2);
    for (linked, dp) in [(false, 0.0), (false, 0.004), (true, -0.004), (true, 0.0)] {
        let x = [p + dp, beta];
        let u = [0.003, 0.01];
        let r =
            b::amplification_end_moments_propagate(x, u, linked.then_some([[1.0; 2]; 2])).unwrap();
        assert_eq!(r.output.warning.unwrap().input, "beta");
        let mc = monte_carlo(x, u, linked, |[p, bt]| {
            b::amplification_end_moments(p.clamp(0.0, 0.999), bt.clamp(-1.0, 1.0)).unwrap()
        });
        assert!(r.output.std_dev >= 0.99 * mc, "{} < {mc}", r.output.std_dev);
    }
    // Far inside the inactive branch the output is exactly 1 with no uncertainty.
    let r = b::amplification_end_moments_u(m(0.01, 0.0001), m(0.2, 0.001)).unwrap();
    assert_eq!((r.value, r.std_dev, r.warning), (1.0, 0.0, None));
}

#[test]
fn tangent_modulus_slope_at_zero_stress() {
    // n < 2: the slope in sigma is infinite at sigma = 0.
    let bad = j::tangent_modulus_u(ex(2e5), ex(250.0), ex(1.5), m(0.0, 1.0));
    assert!(matches!(bad, Err(UncertainError::Unavailable(r)) if r.reason.starts_with("sigma")));
    // Exact inputs give the plain value and 0, also at sigma = 0.
    let ok = j::tangent_modulus_u(ex(2e5), ex(250.0), ex(1.5), ex(0.0)).unwrap();
    assert_eq!((ok.value, ok.std_dev), (2e5, 0.0));
    // The full gradient is promised, so propagate refuses an exact input there too.
    assert!(j::tangent_modulus_propagate([2e5, 250.0, 1.5, 0.0], [0.0; 4], None).is_err());
    // n >= 2: a finite slope.
    let two =
        j::tangent_modulus_propagate([2e5, 250.0, 2.0, 0.0], [0.0, 0.0, 0.0, 1.0], None).unwrap();
    assert!(two.gradient[3] < 0.0 && two.output.std_dev > 0.0);
    // Slopes at 3 and n > 2 give 0 at sigma = 0.
    assert_eq!(
        j::tangent_modulus_propagate([2e5, 250.0, 3.0, 0.0], [0.0; 4], None)
            .unwrap()
            .gradient[3],
        0.0
    );
}

#[test]
fn bad_inputs_are_refused() {
    assert!(matches!(
        Measured::new(0.5, f64::NAN).map_err(UncertainError::from),
        Err(UncertainError::BadStdDev { .. })
    ));
    assert!(matches!(
        b::amplification_end_moments_propagate(
            [0.5, 0.5],
            [0.0; 2],
            Some([[1.0, 0.2], [0.0, 1.0]])
        ),
        Err(UncertainError::BadCorrelation { .. })
    ));
    assert!(matches!(
        j::rankine_stress_propagate([250.0, 2e5, 50.0], [-1.0, 0.0, 0.0], None),
        Err(UncertainError::BadStdDev {
            input: "yield_stress"
        })
    ));
}
