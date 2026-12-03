//! Tests that kill mutants of the plate and Euler rows.
//! Each test names the boundary or the bits that a changed operator would break.

use core::f64::consts::PI;
use ricemath_stability::euler::{euler_load_foundation, stepped_column_factor};
use ricemath_stability::plate::{plate_k_compression_clamped, plate_k_compression_free_edge};

fn close(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * b.abs()
}

#[test]
fn stepped_column_equal_loads_give_the_cantilever_load() {
    // Given equal axial factors n and equal stiffness, the column is one cantilever of length
    // l1 + l2 carrying n times the load, so P = pi^2 E I / (n (2 L)^2).
    for (n, l1, l2) in [(3.0_f64, 1.0, 2.5), (0.5, 2.0, 1.0), (7.0, 0.75, 0.25)] {
        let p = stepped_column_factor(2.0_f64, 3.0, l1, n, 3.0, l2, n).unwrap();
        let exact = PI * PI * 2.0 * 3.0 / (n * (2.0 * (l1 + l2)) * (2.0 * (l1 + l2)));
        assert!(close(p, exact, 1e-9), "n = {n}: {p} vs {exact}");
    }
}

#[test]
fn foundation_picks_each_neighbour_and_keeps_the_lower_on_a_tie() {
    // With l = pi and E I = 1 the load of m half waves is m^2 + k_f / m^2.
    // k_f = 16: m = 2 gives 8, m = 3 gives 9 + 16/9, so the lower index wins.
    let [p, m] = euler_load_foundation(1.0_f64, 1.0, PI, 16.0).unwrap();
    assert!(close(p, 8.0, 1e-12) && (m - 2.0).abs() < 0.5, "{p} {m}");
    // k_f = 70.7281: m0 = 2 gives 21.68, m1 = 3 gives 16.86, so the upper index wins.
    let [p, m] = euler_load_foundation(1.0_f64, 1.0, PI, 70.7281).unwrap();
    assert!(
        close(p, 9.0 + 70.7281 / 9.0, 1e-12) && (m - 3.0).abs() < 0.5,
        "{p} {m}"
    );
    // k_f = 4: m = 1 and m = 2 both give exactly 5 in floats; the tie keeps m = 1.
    let [p, m] = euler_load_foundation(1.0_f64, 1.0, PI, 4.0).unwrap();
    assert_eq!(p.to_bits(), 5.0_f64.to_bits());
    assert_eq!(m.to_bits(), 1.0_f64.to_bits());
}

#[test]
fn clamped_plate_long_limit_and_half_wave_number() {
    // Long plates tend to one minimum coefficient, reached near m = 1.5133 alpha.
    // The large alpha also makes a linear scan or a crawling search run for minutes.
    let mut previous = f64::INFINITY;
    for alpha in [50.0_f64, 1000.0, 1.0e6, 1.0e9] {
        let [k, m] = plate_k_compression_clamped(alpha).unwrap();
        assert!(k > 6.9709 && k < 6.9711, "alpha {alpha}: k {k}");
        assert!(
            (m - m.floor()).abs() < 0.5 && (m / alpha - 1.5133).abs() < 0.02,
            "alpha {alpha}: m {m}"
        );
        assert!(k <= previous, "k falls to its limit");
        previous = k;
    }
}

#[test]
fn clamped_plate_overflow_boundary_of_the_leading_term() {
    // For alpha near 9e-155 the coefficient (about 1.2e308) is finite but q is above 1e154.
    let [k, m] = plate_k_compression_clamped(9.2e-155_f64).unwrap();
    assert!(
        k.is_finite() && k > 1.0e308 && (m - 1.0).abs() < 0.5,
        "{k} {m}"
    );
}

#[test]
fn free_edge_coefficient_falls_with_alpha_and_with_poisson_ratio() {
    // Every root is found, the coefficient falls with alpha and falls with nu.
    let alphas = [
        0.8_f64, 0.9, 1.0, 1.1, 1.2, 1.35, 1.5, 1.75, 2.0, 2.5, 3.0, 4.0, 5.0, 7.0, 10.0, 20.0,
        50.0, 100.0, 1000.0,
    ];
    let mut previous = [f64::INFINITY; 3];
    for alpha in alphas {
        let mut row = [0.0_f64; 3];
        for (slot, nu) in row.iter_mut().zip([0.0, 0.3, 0.5]) {
            *slot = plate_k_compression_free_edge(alpha, nu)
                .unwrap_or_else(|e| panic!("alpha {alpha} nu {nu}: {e:?}"));
        }
        for ((k, p), nu) in row.iter().zip(previous.iter()).zip([0.0, 0.3, 0.5]) {
            assert!(k < p, "alpha {alpha} nu {nu}: {k} not below {p}");
        }
        assert!(row[0] > row[1] && row[1] > row[2], "alpha {alpha}: {row:?}");
        previous = row;
    }
    // Long plates: the doc example bounds.
    let k = plate_k_compression_free_edge(20.0_f64, 0.3).unwrap();
    assert!(k > 0.4 && k < 0.5);
}
