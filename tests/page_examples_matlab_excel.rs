//! Replay of the per-function examples of docs/matlab.md and docs/excel-xll.md through the core.

use ricemath_stability as rs;

type Fail = Box<dyn core::error::Error>;

const MATLAB: &str = include_str!("../docs/matlab.md");
const EXCEL: &str = include_str!("../docs/excel-xll.md");
const COUNT: usize = 21;
const MATLAB_COUNT: usize = 40;

/// Call one function of the core by its lower case name; an error gives its text.
fn call(name: &str, a: &[f64]) -> Result<Vec<f64>, String> {
    let g = |i: usize| a.get(i).copied().unwrap_or(f64::NAN);
    let one = |r: Result<f64, rs::Error>| r.map(|v| vec![v]).map_err(|e| e.to_string());
    let two = |r: Result<[f64; 2], rs::Error>| r.map(|v| v.to_vec()).map_err(|e| e.to_string());
    match name {
        "euler_load" => one(rs::euler_load(g(0), g(1), g(2))),
        "euler_stress" => one(rs::euler_stress(g(0), g(1))),
        "euler_slenderness" => one(rs::euler_slenderness(g(0), g(1))),
        "secant_max_stress" => one(rs::secant_max_stress(g(0), g(1), g(2), g(3))),
        "secant_yield_stress" => one(rs::secant_yield_stress(g(0), g(1), g(2), g(3))),
        "johnson_transition" => one(rs::johnson_transition(g(0), g(1))),
        "johnson_stress" => one(rs::johnson_stress(g(0), g(1), g(2))),
        "rankine_stress" => one(rs::rankine_stress(g(0), g(1), g(2))),
        "k_braced" => one(rs::k_braced(g(0), g(1))),
        "k_sway" => one(rs::k_sway(g(0), g(1))),
        "torsional_load" => one(rs::torsional_load(g(0), g(1), g(2), g(3), g(4), g(5))),
        "flexural_torsional_symmetric" => one(rs::flexural_torsional_symmetric(g(0), g(1), g(2))),
        "flexural_torsional_load" => one(rs::flexural_torsional_load(
            g(0),
            g(1),
            g(2),
            g(3),
            g(4),
            g(5),
        )),
        "ltb_moment" => one(rs::ltb_moment(
            g(0),
            g(1),
            g(2),
            g(3),
            g(4),
            g(5),
            g(6),
            g(7),
        )),
        "ltb_length" => one(rs::ltb_length(g(0), g(1), g(2), g(3), g(4), g(5))),
        "plate_k_compression" => two(rs::plate_k_compression(g(0))),
        "plate_k_biaxial" => two(rs::plate_k_biaxial(g(0), g(1))),
        "plate_critical_stress" => one(rs::plate_critical_stress(g(0), g(1), g(2), g(3), g(4))),
        "amplification_uniform_load" => one(rs::amplification_uniform_load(g(0))),
        "amplification_point_load" => one(rs::amplification_point_load(g(0))),
        "amplification_end_moments" => one(rs::amplification_end_moments(g(0), g(1))),
        _ => call_more(name, a),
    }
}

/// Call the functions of the second group by their lower case names.
fn call_more(name: &str, a: &[f64]) -> Result<Vec<f64>, String> {
    let g = |i: usize| a.get(i).copied().unwrap_or(f64::NAN);
    let one = |r: Result<f64, rs::Error>| r.map(|v| vec![v]).map_err(|e| e.to_string());
    let two = |r: Result<[f64; 2], rs::Error>| r.map(|v| v.to_vec()).map_err(|e| e.to_string());
    match name {
        "amplification_fixed_point_load" => {
            one(rs::beamcolumn::amplification_fixed_point_load(g(0)))
        }
        "amplification_fixed_uniform_end" => {
            one(rs::beamcolumn::amplification_fixed_uniform_end(g(0)))
        }
        "amplification_fixed_uniform_mid" => {
            one(rs::beamcolumn::amplification_fixed_uniform_mid(g(0)))
        }
        "deflection_amplification_fixed_point_load" => one(
            rs::beamcolumn::deflection_amplification_fixed_point_load(g(0)),
        ),
        "deflection_amplification_fixed_uniform_load" => one(
            rs::beamcolumn::deflection_amplification_fixed_uniform_load(g(0)),
        ),
        "deflection_amplification_point_load" => {
            one(rs::beamcolumn::deflection_amplification_point_load(g(0)))
        }
        "deflection_amplification_uniform_load" => {
            one(rs::beamcolumn::deflection_amplification_uniform_load(g(0)))
        }
        "g_for_k_braced" => one(rs::alignment::g_for_k_braced(g(0), g(1))),
        "g_for_k_sway" => one(rs::alignment::g_for_k_sway(g(0), g(1))),
        "plate_k_compression_free_edge" => {
            one(rs::plate::plate_k_compression_free_edge(g(0), g(1)))
        }
        "tangent_modulus" => one(rs::johnson::tangent_modulus(g(0), g(1), g(2), g(3))),
        "tangent_modulus_stress" => {
            one(rs::johnson::tangent_modulus_stress(g(0), g(1), g(2), g(3)))
        }
        "secant_max_stress_unequal" => one(rs::secant::secant_max_stress_unequal(
            g(0),
            g(1),
            g(2),
            g(3),
            g(4),
        )),
        "secant_yield_stress_unequal" => one(rs::secant::secant_yield_stress_unequal(
            g(0),
            g(1),
            g(2),
            g(3),
            g(4),
        )),
        "ltb_moment_monosymmetric" => one(rs::ltb::ltb_moment_monosymmetric(
            g(0),
            g(1),
            g(2),
            g(3),
            g(4),
            g(5),
            g(6),
        )),
        "stepped_column_factor" => one(rs::euler::stepped_column_factor(
            g(0),
            g(1),
            g(2),
            g(3),
            g(4),
            g(5),
            g(6),
        )),
        "euler_load_foundation" => two(rs::euler::euler_load_foundation(g(0), g(1), g(2), g(3))),
        "plate_k_compression_clamped" => two(rs::plate::plate_k_compression_clamped(g(0))),
        "stability_functions" => two(rs::alignment::stability_functions(g(0))),
        _ => Err(format!("unknown function {name}")),
    }
}

/// Return the text between the first `(` after `start` and the next `)`, split at commas.
fn arguments(line: &str, start: usize) -> Result<Vec<f64>, Fail> {
    let rest = line.get(start..).ok_or("start")?;
    let (_, rest) = rest.split_once('(').ok_or("open bracket")?;
    let (inside, _) = rest.split_once(')').ok_or("close bracket")?;
    let mut values = Vec::new();
    for part in inside.split(',').filter(|p| !p.trim().is_empty()) {
        values.push(part.trim().parse::<f64>()?);
    }
    Ok(values)
}

/// Return the name of the function that follows `prefix` in `line`, and the position after it.
fn name_after(line: &str, prefix: &str) -> Result<(String, usize), Fail> {
    let at = line.find(prefix).ok_or("prefix")? + prefix.len();
    let word: String = line
        .get(at..)
        .ok_or("name")?
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect();
    Ok((word.to_lowercase(), at))
}

/// Return the first line of the next text block after line number `from`.
fn result_after(lines: &[&str], from: usize) -> Result<String, Fail> {
    let tail = lines.get(from + 1..).ok_or("tail")?;
    let fence = tail
        .iter()
        .position(|l| l.starts_with("```text"))
        .ok_or("text block")?;
    Ok(tail.get(fence + 1).ok_or("result line")?.trim().to_string())
}

/// Compare a shown result with the computed one; both agree to 12 significant digits.
fn same(shown: &str, found: &Result<Vec<f64>, String>) -> Result<bool, Fail> {
    Ok(match found {
        Err(_) => shown.starts_with('#'),
        Ok(values) => {
            let words: Vec<&str> = shown.split_whitespace().collect();
            let mut equal = words.len() == values.len();
            for (word, value) in words.iter().zip(values) {
                let rounded: f64 = format!("{value:.11e}").parse()?;
                equal &= word.parse::<f64>()?.to_bits() == rounded.to_bits();
            }
            equal
        }
    })
}

/// Replay all examples that start with `marker` on a line; return the names and the faults.
fn replay(page: &str, marker: &str, prefix: &str) -> Result<(Vec<String>, Vec<String>), Fail> {
    let lines: Vec<&str> = page.lines().collect();
    let (mut names, mut faults) = (Vec::new(), Vec::new());
    for (n, line) in lines
        .iter()
        .enumerate()
        .filter(|(_, l)| l.starts_with(marker))
    {
        let (name, at) = name_after(line, prefix)?;
        let shown = if marker == "=" {
            lines.get(n + 1).ok_or("result")?.trim().to_string()
        } else {
            result_after(&lines, n)?
        };
        let found = call(&name, &arguments(line, at)?);
        if !same(&shown, &found)? {
            faults.push(format!(
                "{name}: page shows [{shown}], core gives {found:?}"
            ));
        }
        names.push(name);
    }
    Ok((names, faults))
}

#[test]
fn matlab_page_examples_match_the_core() -> Result<(), Fail> {
    // Given docs/matlab.md, when each function example is replayed, then the shown result agrees.
    let a = replay(MATLAB, "fprintf('%.12g", "ricemath.stability.")?;
    let b = replay(MATLAB, "r = ricemath.stability.", "ricemath.stability.")?;
    let mut names: Vec<String> = a.0.into_iter().chain(b.0).collect();
    let faults: Vec<String> = a.1.into_iter().chain(b.1).collect();
    assert!(faults.is_empty(), "{faults:#?}");
    names.sort();
    names.dedup();
    assert_eq!(
        names.len(),
        MATLAB_COUNT,
        "functions with an example: {names:?}"
    );
    Ok(())
}

#[test]
fn excel_page_examples_match_the_core() -> Result<(), Fail> {
    // Given docs/excel-xll.md, when each formula example is replayed, then the shown result agrees.
    let (mut names, faults) = replay(EXCEL, "=", "=STABILITY.")?;
    assert!(faults.is_empty(), "{faults:#?}");
    names.sort();
    names.dedup();
    assert_eq!(names.len(), COUNT, "functions with an example: {names:?}");
    Ok(())
}

#[test]
#[ignore = "prints the replay results of the page examples"]
fn print_example_results() -> Result<(), Fail> {
    // Given a page example, when this test runs, then it prints the core result for the example.
    for (page, marker, prefix) in [
        (MATLAB, "fprintf('%.12g", "ricemath.stability."),
        (MATLAB, "r = ricemath.stability.", "ricemath.stability."),
    ] {
        for line in page.lines().filter(|l| l.starts_with(marker)) {
            let (name, at) = name_after(line, prefix)?;
            println!("RESULT|{name}|{:?}", call(&name, &arguments(line, at)?));
        }
    }
    Ok(())
}
