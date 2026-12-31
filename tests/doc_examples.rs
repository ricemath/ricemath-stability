//! Executable README examples and checks that its function index covers root exports.

mod common;

use common::Case;
use ricemath_stability::{Error, Float};

fn replay_load<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![ricemath_stability::euler_load(
        c.arg(0),
        c.arg(1),
        c.arg(2),
    )?])
}

use core::cell::RefCell;

thread_local! {
    static OUTPUT: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Keep the text that an example prints, so that a test can compare it with the README.
fn capture(text: &str) {
    OUTPUT.with(|out| {
        out.borrow_mut().push_str(text);
        out.borrow_mut().push('\n');
    });
}

/// Return and clear the text that the examples printed on this thread.
fn take_output() -> String {
    OUTPUT.with(|out| core::mem::take(&mut *out.borrow_mut()))
}

// In the modules below, `println!` keeps its text for the test instead of printing it.
macro_rules! println {
    ($($arg:tt)*) => {
        $crate::capture(&format!($($arg)*))
    };
}

// Each module is the exact copy of one README program. The test below compares the texts.
mod ex_quick_start_result {
    use ricemath_stability::{Error, euler_load};

    pub(crate) fn main() -> Result<(), Error> {
        let load = euler_load(200_000.0_f64, 1.0e6, 3000.0)?;
        println!("load = {load:.1} N");
        Ok(())
    }
}

mod ex_quick_start_error {
    use ricemath_stability::euler_load;

    pub(crate) fn main() {
        match euler_load(200_000.0_f64, 1.0e6, -3000.0) {
            Ok(load) => println!("load = {load:.1} N"),
            Err(error) => println!("error: {error}"),
        }
    }
}

mod ex_euler_load {
    use ricemath_stability::{Error, euler_load};

    pub(crate) fn main() -> Result<(), Error> {
        let load = euler_load(200_000.0_f64, 1.0e6, 3000.0)?;
        println!("critical load = {load:.1} N");
        Ok(())
    }
}

mod ex_euler_stress {
    use ricemath_stability::{Error, euler_stress};

    pub(crate) fn main() -> Result<(), Error> {
        let stress = euler_stress(200_000.0_f64, 100.0)?;
        println!("critical stress = {stress:.2} N/mm²");
        Ok(())
    }
}

mod ex_euler_slenderness {
    use ricemath_stability::{Error, euler_slenderness};

    pub(crate) fn main() -> Result<(), Error> {
        let slenderness = euler_slenderness(200_000.0_f64, 50.0)?;
        println!("slenderness = {slenderness:.2}");
        Ok(())
    }
}

mod ex_secant_max_stress {
    use ricemath_stability::{Error, secant_max_stress};

    pub(crate) fn main() -> Result<(), Error> {
        let stress = secant_max_stress(100.0_f64, 200_000.0, 100.0, 0.2)?;
        println!("largest stress = {stress:.2} N/mm²");
        Ok(())
    }
}

mod ex_secant_yield_stress {
    use ricemath_stability::{Error, secant_yield_stress};

    pub(crate) fn main() -> Result<(), Error> {
        let stress = secant_yield_stress(250.0_f64, 200_000.0, 100.0, 0.2)?;
        println!("stress at first yield = {stress:.2} N/mm²");
        Ok(())
    }
}

mod ex_johnson_transition {
    use ricemath_stability::{Error, johnson_transition};

    pub(crate) fn main() -> Result<(), Error> {
        let transition = johnson_transition(250.0_f64, 200_000.0)?;
        println!("transition slenderness = {transition:.2}");
        Ok(())
    }
}

mod ex_johnson_stress {
    use ricemath_stability::{Error, johnson_stress};

    pub(crate) fn main() -> Result<(), Error> {
        let stress = johnson_stress(250.0_f64, 200_000.0, 60.0)?;
        println!("failure stress = {stress:.2} N/mm²");
        Ok(())
    }
}

mod ex_rankine_stress {
    use ricemath_stability::{Error, rankine_stress};

    pub(crate) fn main() -> Result<(), Error> {
        let stress = rankine_stress(250.0_f64, 200_000.0, 100.0)?;
        println!("failure stress = {stress:.2} N/mm²");
        Ok(())
    }
}

mod ex_k_braced {
    use ricemath_stability::{Error, k_braced};

    pub(crate) fn main() -> Result<(), Error> {
        let k = k_braced(1.0_f64, 1.0)?;
        println!("K = {k:.4}");
        Ok(())
    }
}

mod ex_k_sway {
    use ricemath_stability::{Error, k_sway};

    pub(crate) fn main() -> Result<(), Error> {
        let k = k_sway(1.0_f64, 1.0)?;
        println!("K = {k:.4}");
        Ok(())
    }
}

#[rustfmt::skip] // README lines are at most 72 characters.
mod ex_torsional_load {
    use ricemath_stability::{Error, torsional_load};

    pub(crate) fn main() -> Result<(), Error> {
        let load = torsional_load(
            200_000.0_f64,
            77_000.0,
            2.0e5,
            5.0e9,
            3000.0,
            60.0,
        )?;
        println!("torsional load = {load:.1} N");
        Ok(())
    }
}

mod ex_flexural_torsional_symmetric {
    use ricemath_stability::{Error, flexural_torsional_symmetric};

    pub(crate) fn main() -> Result<(), Error> {
        let load = flexural_torsional_symmetric(1.0e6_f64, 1.5e6, 0.8)?;
        println!("coupled load = {load:.1} N");
        Ok(())
    }
}

#[rustfmt::skip] // README lines are at most 72 characters.
mod ex_flexural_torsional_load {
    use ricemath_stability::{Error, flexural_torsional_load};

    pub(crate) fn main() -> Result<(), Error> {
        let load = flexural_torsional_load(
            1.0e6_f64,
            1.2e6,
            1.5e6,
            20.0,
            30.0,
            80.0,
        )?;
        println!("coupled load = {load:.1} N");
        Ok(())
    }
}

mod ex_ltb_moment {
    use ricemath_stability::{Error, ltb_moment};

    pub(crate) fn main() -> Result<(), Error> {
        let moment = ltb_moment(
            200_000.0_f64,
            77_000.0,
            2.0e6,
            1.0e5,
            1.0e11,
            4000.0,
            1.0,
            1.0,
        )?;
        println!("critical moment = {moment:.1} N·mm");
        Ok(())
    }
}

#[rustfmt::skip] // README lines are at most 72 characters.
mod ex_ltb_length {
    use ricemath_stability::{Error, ltb_length};

    pub(crate) fn main() -> Result<(), Error> {
        let span = ltb_length(
            200_000.0_f64,
            77_000.0,
            2.0e6,
            1.0e5,
            1.0e11,
            2.0e8,
        )?;
        println!("span = {span:.1} mm");
        Ok(())
    }
}

mod ex_plate_k_compression {
    use ricemath_stability::{Error, plate_k_compression};

    pub(crate) fn main() -> Result<(), Error> {
        let [k, m] = plate_k_compression(2.5_f64)?;
        println!("k = {k:.4}, half waves = {m}");
        Ok(())
    }
}

mod ex_plate_k_biaxial {
    use ricemath_stability::{Error, plate_k_biaxial};

    pub(crate) fn main() -> Result<(), Error> {
        let [k, m] = plate_k_biaxial(2.5_f64, 0.5)?;
        println!("k = {k:.4}, half waves = {m}");
        Ok(())
    }
}

#[rustfmt::skip] // README lines are at most 72 characters.
mod ex_plate_critical_stress {
    use ricemath_stability::{Error, plate_critical_stress};

    pub(crate) fn main() -> Result<(), Error> {
        let stress = plate_critical_stress(
            4.0_f64,
            200_000.0,
            0.3,
            10.0,
            400.0,
        )?;
        println!("critical stress = {stress:.2} N/mm²");
        Ok(())
    }
}

mod ex_amplification_uniform_load {
    use ricemath_stability::{Error, amplification_uniform_load};

    pub(crate) fn main() -> Result<(), Error> {
        let factor = amplification_uniform_load(0.3_f64)?;
        println!("amplification = {factor:.4}");
        Ok(())
    }
}

mod ex_amplification_point_load {
    use ricemath_stability::{Error, amplification_point_load};

    pub(crate) fn main() -> Result<(), Error> {
        let factor = amplification_point_load(0.3_f64)?;
        println!("amplification = {factor:.4}");
        Ok(())
    }
}

mod ex_amplification_end_moments {
    use ricemath_stability::{Error, amplification_end_moments};

    pub(crate) fn main() -> Result<(), Error> {
        let factor = amplification_end_moments(0.3_f64, 0.5)?;
        println!("amplification = {factor:.4}");
        Ok(())
    }
}

mod ex_worked_euler_load {
    use ricemath_stability::{Error, euler_load};

    pub(crate) fn main() -> Result<(), Error> {
        let load = euler_load(200_000.0_f64, 1.0e6, 3000.0)?;
        println!("critical load = {load:.1} N");
        Ok(())
    }
}

mod ex_worked_k_braced {
    use ricemath_stability::{Error, k_braced};

    pub(crate) fn main() -> Result<(), Error> {
        let factor = k_braced(1.0_f64, 1.0)?;
        println!("K = {factor:.4}");
        Ok(())
    }
}

mod ex_worked_plate_stress {
    use ricemath_stability::{Error, plate_critical_stress};

    pub(crate) fn main() -> Result<(), Error> {
        let stress = plate_critical_stress(4.0_f64, 200_000.0, 0.3, 10.0, 400.0)?;
        println!("critical stress = {stress:.2} N/mm²");
        Ok(())
    }
}

/// A README example: its module name, and a function that runs the module copy.
type Example = (&'static str, fn() -> Result<(), Error>);
type WorkedExample = (&'static str, fn() -> Result<(), Error>, &'static str);

fn examples() -> Vec<Example> {
    vec![
        ("quick_start_result", ex_quick_start_result::main),
        ("quick_start_error", || {
            ex_quick_start_error::main();
            Ok(())
        }),
        ("euler_load", ex_euler_load::main),
        ("euler_stress", ex_euler_stress::main),
        ("euler_slenderness", ex_euler_slenderness::main),
        ("secant_max_stress", ex_secant_max_stress::main),
        ("secant_yield_stress", ex_secant_yield_stress::main),
        ("johnson_transition", ex_johnson_transition::main),
        ("johnson_stress", ex_johnson_stress::main),
        ("rankine_stress", ex_rankine_stress::main),
        ("k_braced", ex_k_braced::main),
        ("k_sway", ex_k_sway::main),
        ("torsional_load", ex_torsional_load::main),
        (
            "flexural_torsional_symmetric",
            ex_flexural_torsional_symmetric::main,
        ),
        ("flexural_torsional_load", ex_flexural_torsional_load::main),
        ("ltb_moment", ex_ltb_moment::main),
        ("ltb_length", ex_ltb_length::main),
        ("plate_k_compression", ex_plate_k_compression::main),
        ("plate_k_biaxial", ex_plate_k_biaxial::main),
        ("plate_critical_stress", ex_plate_critical_stress::main),
        (
            "amplification_uniform_load",
            ex_amplification_uniform_load::main,
        ),
        (
            "amplification_point_load",
            ex_amplification_point_load::main,
        ),
        (
            "amplification_end_moments",
            ex_amplification_end_moments::main,
        ),
    ]
}

#[test]
fn worked_page_rust_examples_run_and_match_results() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let page_path = root.join("docs/pages/examples.md");
    if !page_path.exists() {
        eprintln!("docs/pages is absent in unpacked crate; skipping page example check");
        return Ok(());
    }
    let page = std::fs::read_to_string(page_path)?;
    let programs: Vec<_> = page
        .split("```rust\n")
        .skip(1)
        .map(|part| {
            let (code, _) = part.split_once("```").ok_or("unclosed Rust block")?;
            Ok(code.trim_end())
        })
        .collect::<Result<_, Box<dyn core::error::Error>>>()?;
    let expected: [WorkedExample; 3] = [
        (
            "worked_euler_load",
            ex_worked_euler_load::main,
            "critical load = 219324.5 N",
        ),
        ("worked_k_braced", ex_worked_k_braced::main, "K = 0.7743"),
        (
            "worked_plate_stress",
            ex_worked_plate_stress::main,
            "critical stress = 451.90 N/mm²",
        ),
    ];
    assert_eq!(
        programs.len(),
        expected.len(),
        "one Rust example per worked task"
    );
    for ((name, run, shown), code) in expected.into_iter().zip(programs) {
        assert_eq!(
            module_copy(name).ok_or(name)?,
            code,
            "{name} differs from its tested copy"
        );
        take_output();
        run()?;
        assert_eq!(take_output().trim_end(), shown, "{name}");
    }
    Ok(())
}

/// Return the text of module `ex_<name>` of this file, without its indent and its braces.
fn module_copy(name: &str) -> Option<String> {
    let source = include_str!("doc_examples.rs");
    let (_, tail) = source.split_once(&format!("\nmod ex_{name} {{\n"))?;
    let (body, _) = tail.split_once("\n}\n")?;
    // The copy has `pub(crate)` so that the test can call it; the README shows a plain `fn main`.
    let lines: Vec<_> = body
        .lines()
        .map(|line| line.strip_prefix("    ").unwrap_or(line))
        .map(|line| line.replacen("pub(crate) fn main", "fn main", 1))
        .collect();
    Some(lines.join("\n"))
}

#[test]
fn readme_examples_run_and_print_the_shown_result() -> Result<(), Box<dyn core::error::Error>> {
    // Given each README program, when its tested copy runs, then the copy is the same text
    // and the printed result is the block after it.
    let readme = include_str!("../README.md");
    let mut pairs = Vec::new();
    for part in readme.split("```rust\n").skip(1) {
        let (code, rest) = part.split_once("```\n").ok_or("unclosed rust block")?;
        let shown = rest
            .strip_prefix("\n```text\n")
            .and_then(|text| text.split_once("```"))
            .map(|(text, _)| text)
            .ok_or("a rust block has no result block")?;
        pairs.push((code.trim_end(), shown.trim_end()));
    }
    let list = examples();
    assert_eq!(pairs.len(), list.len(), "one result block for each program");
    let mut faults = Vec::new();
    for ((code, shown), (name, run)) in pairs.into_iter().zip(list) {
        let copy = module_copy(name).ok_or(name)?;
        if copy != code {
            faults.push(format!("{name}: the README program differs from its copy"));
        }
        take_output();
        run()?;
        let printed = take_output();
        if printed.trim_end() != shown {
            faults.push(format!(
                "{name}: printed {:?}, README shows {shown:?}",
                printed.trim_end()
            ));
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
    Ok(())
}

#[test]
fn readme_index_covers_root_functions() -> Result<(), Box<dyn core::error::Error>> {
    // Given the crate root, when its function re-exports are read, then each has an index row.
    let root = include_str!("../src/lib.rs");
    let readme = include_str!("../README.md");
    let (_, exports) = root
        .split_once("// Root-level re-exports")
        .ok_or("missing exports")?;
    let (exports, _) = exports
        .split_once("/// The crate version")
        .ok_or("missing version")?;
    // Generated forms follow their plain function in the README.
    let generated = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src/generated"))?
        .map(|entry| std::fs::read_to_string(entry?.path()))
        .collect::<Result<Vec<_>, std::io::Error>>()?;
    for statement in exports.split(';').filter(|s| s.contains("pub use")) {
        let (_, names) = statement.split_once('{').ok_or("missing export group")?;
        for name in names.trim_end().trim_end_matches('}').split(',') {
            let name = name.trim();
            let is_generated = generated.iter().any(|source| {
                source.lines().any(|line| {
                    line.strip_prefix("pub fn ")
                        .and_then(|rest| rest.split(['<', '(']).next())
                        == Some(name)
                })
            });
            if !name.is_empty() && !is_generated {
                let row = format!("\n- [`{name}`](#{name}): returns ");
                assert!(readme.contains(&row), "missing index row of {name}");
                let section = format!("\n### `{name}`\n");
                assert!(readme.contains(&section), "missing section of {name}");
            }
        }
    }
    Ok(())
}

#[test]
fn readme_sections_come_in_order() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README, when read in order, then its sections are present in the planned order.
    let readme = include_str!("../README.md");
    let mut remainder = readme;
    for heading in [
        "\n## Install\n",
        "\n## Quick start\n",
        "\n## Functions\n",
        "\n## Errors\n",
        "\n## Number types\n",
        "\n## Accuracy\n",
        "\n## Sources\n",
        "\n## Release notes\n",
        "\n## Help\n",
        "<!-- user-page -->",
    ] {
        let (_, tail) = remainder.split_once(heading).ok_or(heading)?;
        remainder = tail;
    }
    Ok(())
}

#[test]
fn readme_example_inputs_replay_oracle() {
    common::replay::<f64, _>("euler_load", "-", replay_load::<f64>);
    common::replay::<f32, _>("euler_load", "-", replay_load::<f32>);
}

#[test]
fn readme_install_matches_package() {
    // Given the package, when installing from the README, then its name and version agree.
    let dependency = format!(
        "{} = \"{}.{}\"",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION_MAJOR"),
        env!("CARGO_PKG_VERSION_MINOR")
    );
    assert!(include_str!("../README.md").contains(&dependency));
}

#[test]
fn search_metadata_respects_limits() -> Result<(), Box<dyn core::error::Error>> {
    // Given search metadata, when indexed, then descriptions and tags meet the packet limits.
    let description = env!("CARGO_PKG_DESCRIPTION");
    assert!(!description.is_empty() && description.chars().count() <= 200);
    let manifest = include_str!("../Cargo.toml");
    let metadata = include_str!("../docs/metadata.toml");
    for (document, key, end, minimum, maximum) in [
        (manifest, "keywords", ']', 1, 5),
        (manifest, "categories", ']', 1, 5),
        (metadata, "description", '\n', 1, 1),
        (metadata, "topics", ']', 1, 20),
        (metadata, "search_phrases", ']', 10, 20),
    ] {
        let (_, value) = document
            .split_once(&format!("{key} = "))
            .ok_or("missing metadata key")?;
        let (value, _) = value.split_once(end).ok_or("unclosed metadata value")?;
        let values: Vec<_> = value.split('"').skip(1).step_by(2).collect();
        assert!((minimum..=maximum).contains(&values.len()), "{key}");
        for value in values {
            assert_ne!(value, "");
            if key == "description" {
                assert!(value.chars().count() <= 350);
            } else if key == "categories" {
                // Selected package slugs, not a category registry.
                assert!(["science", "mathematics", "no-std"].contains(&value));
            } else if key == "topics" || key == "keywords" {
                assert!(value.chars().all(|c| c.is_ascii_lowercase() || c == '-'));
                assert!(!value.starts_with('-') && !value.ends_with('-'));
            }
        }
    }
    Ok(())
}

#[test]
fn guide_pages_match_runnable_examples() -> Result<(), Box<dyn core::error::Error>> {
    // Given each guide, when read, then its task sections and exact runnable example exist.
    let source = include_str!("doc_examples.rs");
    for page in [
        "euler-column-buckling",
        "secant-column-stress",
        "johnson-rankine-column-stress",
        "alignment-chart-effective-length",
        "torsional-column-buckling",
        "lateral-torsional-beam-buckling",
        "simply-supported-plate-buckling",
        "beam-column-moment-amplification",
    ] {
        let path = format!("docs/guide/{page}.md");
        assert!(include_str!("../README.md").contains(&path));
        let guide =
            std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path))?;
        assert!(guide.lines().count() <= 70, "{page}");
        for heading in [
            "## Compute",
            "## Inputs",
            "## Handle errors",
            "## Accuracy",
            "## Pitfalls",
            "## Related",
        ] {
            assert!(guide.contains(heading), "{page}: {heading}");
        }
        let mut blocks = guide.split("```rust\n").skip(1);
        let (body, _) = blocks
            .next()
            .ok_or("missing Rust example")?
            .split_once("```")
            .ok_or("unclosed example")?;
        assert!(
            blocks.next().is_none(),
            "expected one complete example per page"
        );
        let test = format!(
            "fn {}_block_1() -> Result<(), Box<dyn core::error::Error>> {{\n",
            page.replace('-', "_")
        );
        let (_, tail) = source.split_once(&test).ok_or("missing example test")?;
        let (copied, _) = tail.split_once("\n}").ok_or("unclosed test")?;
        let copied = copied
            .lines()
            .map(|line| line.strip_prefix("    ").unwrap_or(line))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(body.trim_end(), copied, "{page}");
    }
    Ok(())
}

#[test]
fn euler_column_buckling_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_stability::{euler_load, euler_slenderness, euler_stress};
    use std::io::Write;
    // N and mm: E in N/mm² (MPa), I in mm⁴, effective length in mm.
    let e = 200_000.0_f64;
    let load = euler_load(e, 1.0e6, 3000.0)?;
    let stress = euler_stress(e, 100.0)?; // Slenderness L_eff/r is dimensionless.
    let slenderness = euler_slenderness(e, stress)?;
    assert!(load > 0.0 && (slenderness - 100.0).abs() < 1e-12);
    writeln!(
        std::io::stdout(),
        "P_cr = {load} N; stress = {stress} MPa; slenderness = {slenderness}"
    )?;
    Ok(())
}

#[test]
fn secant_column_stress_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_stability::{euler_stress, secant_max_stress, secant_yield_stress};
    use std::io::Write;
    // E and yield stress in MPa; slenderness and ecc = e_load*c/r² have no units.
    let e = 200_000.0_f64;
    let yield_stress = 250.0;
    let average = secant_yield_stress(yield_stress, e, 100.0, 0.25)?;
    let maximum = secant_max_stress(average, e, 100.0, 0.25)?;
    assert!(average < yield_stress && average < euler_stress(e, 100.0)?);
    assert!((maximum - yield_stress).abs() < 1e-12);
    writeln!(
        std::io::stdout(),
        "Average stress at first yield = {average} MPa; maximum = {maximum} MPa"
    )?;
    Ok(())
}

#[test]
fn johnson_rankine_column_stress_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_stability::{johnson_stress, johnson_transition, rankine_stress};
    use std::io::Write;
    // Yield stress and E in MPa; slenderness L_eff/r is dimensionless.
    let sy = 250.0_f64;
    let e = 200_000.0;
    let transition = johnson_transition(sy, e)?;
    let johnson = johnson_stress(sy, e, 80.0)?;
    let rankine = rankine_stress(sy, e, 80.0)?;
    assert!(johnson > 0.0 && johnson < sy && rankine > 0.0 && rankine < sy);
    assert!((johnson_stress(sy, e, transition)? - sy / 2.0).abs() < 1e-12);
    writeln!(
        std::io::stdout(),
        "Transition slenderness = {transition}; Johnson = {johnson} MPa; Rankine-Gordon = {rankine} MPa"
    )?;
    Ok(())
}

#[test]
fn alignment_chart_effective_length_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_stability::{euler_load, k_braced, k_sway};
    use std::io::Write;
    // End ratios G are dimensionless; member length is in mm.
    let braced = k_braced(1.0_f64, 1.0)?;
    let sway = k_sway(1.0_f64, 1.0)?;
    let length = 3000.0;
    // E in MPa, I in mm⁴, K*L in mm gives load in N.
    let load = euler_load(200_000.0, 1.0e6, braced * length)?;
    assert!(braced > 0.5 && braced < 1.0 && sway > 1.0);
    writeln!(
        std::io::stdout(),
        "K_braced = {braced}; K_sway = {sway}; braced P_cr = {load} N"
    )?;
    Ok(())
}

#[test]
fn torsional_column_buckling_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_stability::{flexural_torsional_symmetric, torsional_load};
    use std::io::Write;
    // N and mm: E, G in N/mm², J in mm⁴, Cw in mm⁶, lengths in mm.
    let pz = torsional_load(200_000.0_f64, 77_000.0, 1.0e5, 1.0e10, 3000.0, 100.0)?;
    // Loads in N; h = 1 - y0²/r0² is dimensionless.
    let coupled = flexural_torsional_symmetric(1.0e6, pz, 0.8)?;
    assert!(pz > 0.0 && coupled > 0.0 && coupled <= 1.0e6_f64.min(pz));
    writeln!(std::io::stdout(), "P_z = {pz} N; coupled = {coupled} N")?;
    Ok(())
}

#[test]
fn lateral_torsional_beam_buckling_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_stability::{ltb_length, ltb_moment};
    use std::io::Write;
    // N and mm: E, G in N/mm², Iy and J in mm⁴, Cw in mm⁶, span in mm.
    let (e, g, iy, j, cw) = (200_000.0_f64, 77_000.0, 2.0e6, 1.0e5, 5.0e9);
    // k and kw are dimensionless end factors; 1 means free to rotate and warp.
    let m = ltb_moment(e, g, iy, j, cw, 4000.0, 1.0, 1.0)?;
    let span = ltb_length(e, g, iy, j, cw, m)?; // m in N·mm.
    assert!(m > 0.0 && (span - 4000.0).abs() < 1e-6 * 4000.0);
    writeln!(std::io::stdout(), "M_cr = {m} N·mm; span = {span} mm")?;
    Ok(())
}

#[test]
fn simply_supported_plate_buckling_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_stability::{plate_critical_stress, plate_k_compression};
    use std::io::Write;
    // alpha = a/b is dimensionless; a square plate has alpha = 1.
    let [k, m] = plate_k_compression(1.0_f64)?;
    // E in N/mm², nu dimensionless, thickness t and width b in mm; result in N/mm².
    let stress = plate_critical_stress(k, 200_000.0, 0.3, 10.0, 500.0)?;
    assert!((k - 4.0).abs() < 1e-9 && m >= 1.0 && stress > 0.0);
    writeln!(
        std::io::stdout(),
        "k = {k}; half waves = {m}; stress = {stress} MPa"
    )?;
    Ok(())
}

#[test]
fn beam_column_moment_amplification_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_stability::{
        amplification_end_moments, amplification_point_load, amplification_uniform_load, euler_load,
    };
    use std::io::Write;
    // N and mm. P_e is the Euler load of the pinned column.
    let pe = euler_load(200_000.0_f64, 1.0e6, 3000.0)?;
    let axial = 100_000.0; // axial load P in N
    let p = axial / pe; // load ratio P/P_e, dimensionless
    let uniform = amplification_uniform_load(p)?;
    let point = amplification_point_load(p)?;
    let ends = amplification_end_moments(p, 0.0)?; // beta = M_A/M_B
    assert!(uniform > 1.0 && point > 1.0 && ends >= 1.0 - 1e-12);
    writeln!(
        std::io::stdout(),
        "uniform = {uniform}; point = {point}; ends = {ends}"
    )?;
    Ok(())
}
