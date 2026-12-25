//! COBOL uncertain calls: the COBOL test program runs against `tests/data/uncertain_reference.tsv`,
//! the example shows the `near_limit` note, every function with a `_propagate` export has its
//! `-U` entry, and the user page shows the plain call first. Without cobc the build tests are
//! skipped, as in tools/gate.sh.
#[cfg(unix)]
use std::process::Command;

#[cfg(unix)]
mod tool_present;

#[cfg(unix)]
fn run_script(mode: &str) -> String {
    let out = Command::new("bash").args(["cobol/run.sh", mode]).output();
    out.map(|o| String::from_utf8_lossy(&[o.stdout, o.stderr].concat()).into_owned())
        .unwrap_or_default()
}

/// Given the reference table, when the COBOL calls through the -U entries run, then value,
/// `std_dev` and gradient agree, the value has the bits of the plain result, the `near_limit` note
/// has the input name, an unavailable output has a reason, and a bad `std_dev` is an error that
/// names `std_dev`.
#[cfg(unix)]
#[test]
fn cobol_agrees_with_the_reference_table() {
    if !tool_present::tool_present("cobc", "--version")
        || !tool_present::tool_present("bash", "--version")
    {
        return;
    }
    let text = run_script("test");
    assert!(text.lines().any(|l| l == "UNCERTAIN OK"), "{text}");
}

/// Given the new example with an input near its limit, when it runs, then it gives the result and
/// shows the `near_limit` text with the input name.
#[cfg(unix)]
#[test]
fn example_shows_the_near_limit_note() {
    if !tool_present::tool_present("cobc", "--version")
        || !tool_present::tool_present("bash", "--version")
    {
        return;
    }
    let text = run_script("uncertain-example");
    assert!(text.contains("Euler load: "), "{text}");
    assert!(text.lines().any(|l| l == "Note: near_limit: e"), "{text}");
}

/// Given the in-scope functions with a `_propagate` export in the C header, when the COBOL
/// copybook is read, then each function has its -U entry.
#[test]
fn each_function_in_scope_has_a_cobol_entry() {
    let header = std::fs::read_to_string("capi/include/ricemath_stability_uncertain.h");
    let copy = std::fs::read_to_string("cobol/copy/ricemath-stability-uncertain.cpy");
    let (Ok(header), Ok(copy)) = (header, copy) else {
        panic!("the header or the copybook cannot be read");
    };
    let names: Vec<&str> = header
        .lines()
        .filter_map(|l| l.strip_prefix("int32_t rm_stability_"))
        .filter(|l| l.contains("_propagate(const double"))
        .filter_map(|l| l.split("_propagate(").next())
        .collect();
    assert!(names.len() >= 40, "{}", names.len());
    for name in names {
        let plain = format!("VALUE \"{name}\".");
        assert!(copy.contains(&plain), "no -U entry for {name}");
    }
}

/// Given the COBOL user page, when it is read, then the plain call comes first with no word about
/// uncertainty, and a later section has both calls, the note, and the sentence that plain calls do
/// not change.
#[test]
fn page_shows_the_plain_call_first() {
    let page = std::fs::read_to_string("docs/pages/functions.md").unwrap_or_default();
    let section = page.find("## Uncertainty in COBOL");
    assert!(section.is_some());
    let at = section.unwrap_or(0);
    let tail = &page[at..];
    assert!(page.find("## Uncertainty in Rust").is_some_and(|r| r < at));
    assert!(tail.contains("Plain calls do not change."));
    assert!(tail.contains("rm_stability_euler_load") && tail.contains("RM-EULER-LOAD-U"));
    assert!(tail.contains("near_limit: e") && tail.contains("RM-STABILITY-NOTE-TEXT"));
    let before = page.get(..page.find("## Uncertainty in Rust").unwrap_or(0));
    // The Languages line names every language, so it is not part of the check.
    let plain_text = before.map(|b| {
        b.lines()
            .filter(|line| !line.starts_with("**Languages:**"))
            .collect::<Vec<_>>()
            .join("\n")
    });
    assert!(plain_text.is_some_and(|b| !b.to_lowercase().contains("cobol")));
}
