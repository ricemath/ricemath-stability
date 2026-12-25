//! Runs the examples of docs/guide/numbers-with-an-uncertainty.md and compares their output.

use ricemath_stability::{euler::euler_load_u, euler_load, uncertain::Measured};

const PAGE: &str = include_str!("../docs/guide/numbers-with-an-uncertainty.md");

/// The plain program of the page.
fn plain_program() -> Result<String, Box<dyn core::error::Error>> {
    let load = euler_load(200_000.0_f64, 8.0, 4.0)?;
    Ok(format!("{load}"))
}

/// The uncertain program of the page.
fn uncertain_program() -> Result<String, Box<dyn core::error::Error>> {
    let load = euler_load_u(
        Measured::new(200_000.0_f64, 20.0)?,
        Measured::new(8.0, 0.0008)?,
        Measured::new(4.0, 0.0004)?,
    )?;
    Ok(format!("{} +/- {}", load.value, load.std_dev))
}

/// The warning program of the page.
fn warning_program() -> Result<String, Box<dyn core::error::Error>> {
    let load = euler_load_u(
        Measured::new(200_000.0_f64, 20.0)?,
        Measured::new(8.0, 0.0008)?,
        Measured::new(4.0, 2.0)?,
    )?;
    Ok(format!("{load}"))
}

/// Return the text of the block after a marker line.
fn block_after(marker: &str) -> Option<String> {
    let rest = PAGE.split(marker).nth(1)?;
    let body = rest.split("```text\n").nth(1)?;
    Some(body.split("```").next()?.trim_end().to_string())
}

#[test]
fn rust_examples_print_the_text_of_the_page() -> Result<(), Box<dyn core::error::Error>> {
    // Given the Rust blocks of the page, when they run, then the output is the output on the page.
    assert_eq!(
        block_after("<!-- output: rust plain -->"),
        Some(plain_program()?)
    );
    assert_eq!(
        block_after("<!-- output: rust uncertain -->"),
        Some(uncertain_program()?)
    );
    assert_eq!(
        block_after("<!-- output: rust warning -->"),
        Some(warning_program()?)
    );
    Ok(())
}

#[test]
fn rust_programs_are_the_text_of_the_page() {
    // Given the page, when it is read, then it holds the calls that the test runs.
    assert!(PAGE.contains("euler_load(200_000.0, 8.0, 4.0)?"));
    assert!(PAGE.contains("euler_load_u("));
    assert!(PAGE.contains("Measured::new(200_000.0, 20.0)?"));
}

#[test]
fn plain_value_has_the_bits_of_the_uncertain_value() -> Result<(), Box<dyn core::error::Error>> {
    // Given one set of inputs, when both calls run, then the values have the same bits.
    let plain = euler_load(200_000.0_f64, 8.0, 4.0)?;
    let u = euler_load_u(
        Measured::new(200_000.0_f64, 20.0)?,
        Measured::exact(8.0),
        Measured::exact(4.0),
    )?;
    assert_eq!(plain.to_bits(), u.value.to_bits());
    Ok(())
}
