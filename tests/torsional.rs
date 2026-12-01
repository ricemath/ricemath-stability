//! Tests of the torsional and flexural-torsional buckling loads: the replay of every fixture
//! row with the routes O and X, and route P properties.

mod common;

use common::Case;
use ricemath_stability::torsional::{
    flexural_torsional_load, flexural_torsional_symmetric, torsional_load,
};
use ricemath_stability::{Error, Float};

/// One `torsional_load` row: `args` = `e,g,j,cw,l_z,r0`.
fn torsion<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![torsional_load(
        c.arg(0),
        c.arg(1),
        c.arg(2),
        c.arg(3),
        c.arg(4),
        c.arg(5),
    )?])
}

/// One `flexural_torsional_symmetric` row: `args` = `py,pz,h`.
fn symmetric<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![flexural_torsional_symmetric(
        c.arg(0),
        c.arg(1),
        c.arg(2),
    )?])
}

/// One `flexural_torsional_load` row: `args` = `px,py,pz,x0,y0,r0`.
fn coupled<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![flexural_torsional_load(
        c.arg(0),
        c.arg(1),
        c.arg(2),
        c.arg(3),
        c.arg(4),
        c.arg(5),
    )?])
}

#[test]
fn torsional_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("torsional_load", "-", torsion);
    let b = common::replay::<f32, _>("torsional_load", "-", torsion);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (10, 4, 10, 4));
    let a = common::replay::<f64, _>("flexural_torsional_symmetric", "-", symmetric);
    let b = common::replay::<f32, _>("flexural_torsional_symmetric", "-", symmetric);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (11, 4, 11, 4));
    let a = common::replay::<f64, _>("flexural_torsional_load", "-", coupled);
    let b = common::replay::<f32, _>("flexural_torsional_load", "-", coupled);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (11, 4, 11, 4));
}

#[test]
fn zero_offsets_give_the_minimum_load_exactly() {
    let sections = [
        (3.0_f64, 1.0, 2.0, 1.0),
        (1.0, 4.0, 2.0, 10.0),
        (5.0, 2.0, 8.0, 0.5),
        (4.0, 4.0, 9.0, 3.0),
        (7.0, 7.0, 7.0, 2.0),
        (0.25, 0.5, 0.125, 100.0),
    ];
    for (px, py, pz, r0) in sections {
        let p = flexural_torsional_load(px, py, pz, 0.0, 0.0, r0).unwrap();
        let m = px.min(py).min(pz);
        assert_eq!(p.to_bits(), m.to_bits(), "{px} {py} {pz} {r0}");
    }
    let p = flexural_torsional_load(3.0_f32, 1.5, 2.0, 0.0, 0.0, 4.0).unwrap();
    assert_eq!(p.to_bits(), 1.5_f32.to_bits());
}

#[test]
fn coupled_load_is_below_each_flexural_load() {
    let sections = [
        (3.0e6_f64, 1.0e6, 2.0e6, 20.0, 30.0, 80.0),
        (4.0e6, 1.5e6, 9.0e5, -35.0, 12.0, 60.0),
        (1.0, 2.0, 3.0, 0.5, 0.5, 1.0),
    ];
    for (px, py, pz, x0, y0, r0) in sections {
        let p = flexural_torsional_load(px, py, pz, x0, y0, r0).unwrap();
        assert!(p < px && p < py && p < pz, "{px} {py} {pz} -> {p}");
    }
}

#[test]
fn symmetric_at_full_h_is_the_minimum() {
    let pairs = [
        (3.0_f64, 5.0),
        (5.0, 3.0),
        (4.0, 4.0),
        (1.0e6, 2.5e6),
        (8.0, 1.0),
        (1.0, 1.0e8),
    ];
    for (py, pz) in pairs {
        let p = flexural_torsional_symmetric(py, pz, 1.0).unwrap();
        let m = py.min(pz);
        assert!(
            (p - m).abs() <= 4.0 * f64::EPSILON * m,
            "{py} {pz}: {p} vs {m}"
        );
    }
}

#[test]
fn zero_x_offset_matches_the_symmetric_root() {
    let rows = [
        (2.0e6_f64, 5.0e6, 1.0e6, 40.0, 90.0),
        (3.0e6, 1.0e6, 2.0e6, 30.0, 80.0),
        (1.0e6, 1.0e6, 1.0e6, 10.0, 50.0),
        (4.0, 9.0, 2.0, 0.0, 5.0),
        (8.0, 3.0, 5.0, -2.0, 4.0),
        (1.0, 100.0, 100.0, 10.0, 50.0),
        (1.0e6, 100.0, 200.0, 30.0, 50.0),
        (50.0, 80.0, 20.0, 0.9, 1.0),
        (6.0, 6.0, 6.0, 0.0, 2.0),
    ];
    for (px, py, pz, y0, r0) in rows {
        let h = 1.0 - (y0 / r0) * (y0 / r0);
        let sym = flexural_torsional_symmetric(py, pz, h).unwrap();
        let want = px.min(sym);
        let got = flexural_torsional_load(px, py, pz, 0.0, y0, r0).unwrap();
        assert!(
            (got - want).abs() <= 64.0 * f64::EPSILON * want,
            "{px} {py} {pz} y0={y0} r0={r0}: {got} vs {want}"
        );
    }
}

#[test]
fn input_errors_name_the_argument() {
    assert!(matches!(
        torsional_load(1.0_f64, 1.0, 0.0, 1.0, 1.0, 1.0),
        Err(Error::InvalidInput { name: "j", .. })
    ));
    assert!(matches!(
        torsional_load(1.0_f64, 1.0, 1.0, -1.0, 1.0, 1.0),
        Err(Error::InvalidInput { name: "cw", .. })
    ));
    assert!(matches!(
        flexural_torsional_symmetric(1.0_f64, 1.0, 0.0),
        Err(Error::InvalidInput { name: "h", .. })
    ));
    assert!(matches!(
        flexural_torsional_symmetric(1.0_f64, 1.0, 1.5),
        Err(Error::InvalidInput { name: "h", .. })
    ));
    assert!(matches!(
        flexural_torsional_load(1.0_f64, 1.0, 1.0, 0.0, 1.0, 1.0),
        Err(Error::InvalidInput { name: "r0", .. })
    ));
    assert!(matches!(
        flexural_torsional_load(1.0_f64, 1.0, 1.0, 3.0, 4.0, 4.0),
        Err(Error::InvalidInput { name: "r0", .. })
    ));
    assert!(matches!(
        flexural_torsional_load(1.0_f64, 1.0, 1.0, f64::NAN, 0.0, 1.0),
        Err(Error::InvalidInput { name: "x0", .. })
    ));
}
