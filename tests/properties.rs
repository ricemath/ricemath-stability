//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_stability::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

#[test]
fn euler_stress_and_slenderness_are_inverse_functions() {
    law(13, [(1.0e4, 4.0e5), (20.0, 300.0)], |[e, s]| {
        let stress = euler_stress(e, s).unwrap();
        close(
            "slenderness",
            euler_slenderness(e, stress).unwrap(),
            s,
            1e-12,
        );
    });
}

#[test]
fn euler_load_scales_with_the_inverse_square_of_the_length() {
    law(
        17,
        [(1.0e4, 4.0e5), (1.0e5, 1.0e8), (500.0, 9000.0)],
        |[e, i, l]| {
            let one = euler_load(e, i, l).unwrap();
            close(
                "length",
                euler_load(e, i, 2.0 * l).unwrap(),
                one / 4.0,
                1e-13,
            );
            close(
                "stiffness",
                euler_load(2.0 * e, i, l).unwrap(),
                2.0 * one,
                1e-13,
            );
        },
    );
}

#[test]
fn secant_yield_stress_inverts_secant_max_stress() {
    law(
        19,
        [(200.0, 450.0), (1.0e5, 2.1e5), (20.0, 120.0), (0.0, 1.0)],
        |[y, e, s, c]| {
            let average = secant_yield_stress(y, e, s, c).unwrap();
            assert!(average <= y, "average stress {average} above yield {y}");
            close(
                "peak",
                secant_max_stress(average, e, s, c).unwrap(),
                y,
                1e-9,
            );
        },
    );
}

#[test]
fn johnson_stress_never_rises_with_slenderness_and_starts_at_yield() {
    law(
        23,
        [(200.0, 450.0), (1.0e5, 2.1e5), (0.0, 250.0), (0.0, 250.0)],
        |[y, e, a, b]| {
            let (low, high) = if a < b { (a, b) } else { (b, a) };
            let first = johnson_stress(y, e, low).unwrap();
            let second = johnson_stress(y, e, high).unwrap();
            assert!(second <= first * (1.0 + 1e-12), "{second} above {first}");
            close("start", johnson_stress(y, e, 0.0).unwrap(), y, 1e-13);
        },
    );
}

#[test]
fn effective_length_charts_invert() {
    law(29, [(0.2, 5.0), (0.2, 5.0)], |[ga, gb]| {
        let k = k_braced(ga, gb).unwrap();
        assert!((0.5..=1.0).contains(&k), "braced k {k}");
        close(
            "braced",
            alignment::g_for_k_braced(k, gb).unwrap(),
            ga,
            1e-6,
        );
        let k = k_sway(ga, gb).unwrap();
        assert!(k >= 1.0, "sway k {k}");
        close("sway", alignment::g_for_k_sway(k, gb).unwrap(), ga, 1e-6);
        close("symmetry", k_sway(gb, ga).unwrap(), k, 1e-9);
    });
}

#[test]
fn torsional_load_is_linear_in_the_moduli() {
    law(
        31,
        [
            (1.0e5, 2.1e5),
            (4.0e4, 8.1e4),
            (1.0e5, 1.0e7),
            (1.0e8, 1.0e11),
            (1.0e3, 9.0e3),
            (10.0, 300.0),
        ],
        |[e, g, j, cw, l, r]| {
            let one = torsional_load(e, g, j, cw, l, r).unwrap();
            close(
                "scale",
                torsional_load(2.0 * e, 2.0 * g, j, cw, l, r).unwrap(),
                2.0 * one,
                1e-13,
            );
        },
    );
}

#[test]
fn ltb_length_inverts_ltb_moment() {
    law(
        37,
        [
            (1.0e5, 2.1e5),
            (4.0e4, 8.1e4),
            (1.0e6, 1.0e8),
            (1.0e4, 1.0e6),
            (1.0e9, 1.0e12),
            (1.0e3, 9.0e3),
        ],
        |[e, g, iy, j, cw, l]| {
            let m = ltb_moment(e, g, iy, j, cw, l, 1.0, 1.0).unwrap();
            close("span", ltb_length(e, g, iy, j, cw, m).unwrap(), l, 1e-9);
        },
    );
}

#[test]
fn plate_critical_stress_scales_with_the_square_of_the_slenderness() {
    law(
        41,
        [
            (3.0, 8.0),
            (1.0e5, 2.1e5),
            (0.2, 0.4),
            (5.0, 30.0),
            (100.0, 600.0),
        ],
        |[k, e, nu, t, b]| {
            let one = plate_critical_stress(k, e, nu, t, b).unwrap();
            close(
                "size",
                plate_critical_stress(k, e, nu, 2.0 * t, 2.0 * b).unwrap(),
                one,
                1e-12,
            );
            close(
                "thickness",
                plate_critical_stress(k, e, nu, 2.0 * t, b).unwrap(),
                4.0 * one,
                1e-12,
            );
        },
    );
}

#[test]
fn moment_amplification_is_one_without_load_and_grows_with_it() {
    law(
        43,
        [(0.0, 0.45), (0.0, 0.45), (-1.0, 1.0)],
        |[a, b, beta]| {
            let (low, high) = if a < b { (a, b) } else { (b, a) };
            assert!(
                amplification_uniform_load(low).unwrap()
                    <= amplification_uniform_load(high).unwrap()
            );
            assert!(
                amplification_point_load(low).unwrap() <= amplification_point_load(high).unwrap()
            );
            close(
                "start",
                amplification_end_moments(0.0, beta).unwrap(),
                1.0,
                1e-13,
            );
            close(
                "uniform start",
                amplification_uniform_load(0.0).unwrap(),
                1.0,
                1e-13,
            );
        },
    );
}
