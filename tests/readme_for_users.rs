//! Checks that README.md, the crates.io page, is written for users of the crate.

const README: &str = include_str!("../README.md");

fn position(heading: &str) -> Option<usize> {
    README
        .lines()
        .scan(0_usize, |offset, line| {
            let start = *offset;
            *offset += line.len() + 1;
            Some((start, line))
        })
        .find(|(_, line)| line.trim_end() == heading)
        .map(|(start, _)| start)
}

#[test]
fn readme_starts_with_crate_name_and_description() {
    // Given README.md, when its first lines are read, then the crate name and a description come first.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-stability"));
    assert_eq!(lines.next(), Some(""));
    let intro = lines.next().unwrap_or("");
    assert!(!intro.is_empty() && !intro.starts_with('#'), "{intro}");
    assert!(README.contains("cargo add ricemath-stability"));
}

#[test]
fn readme_headings_come_in_order() -> Result<(), &'static str> {
    // Given README.md, when headings are found, then Install, Example and Citations come in order.
    let install = position("## Install").ok_or("## Install")?;
    let example = position("## Example").ok_or("## Example")?;
    let citations = position("## Citations and licence").ok_or("## Citations and licence")?;
    assert!(install < example && example < citations);
    if let Some(other) = position("## Other languages") {
        assert!(example < other);
    }
    Ok(())
}

#[test]
fn readme_has_no_repository_work_text() {
    // Given README.md, when searched, then it has no text about the work on the repository.
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "README.md contains {text:?}");
    }
}

#[test]
fn readme_other_languages_have_status_and_link() -> Result<(), &'static str> {
    // Given README.md, when each language header is read, then it has a status and a document link.
    let start = position("## Other languages").ok_or("## Other languages")?;
    let mut section = README.get(start..).ok_or("section")?;
    for (heading, document) in [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ] {
        // Each search starts at the previous header, so a missing or misordered header fails.
        let found = section.find(&format!("\n{heading}\n")).ok_or(heading)?;
        let body = section.get(found + heading.len() + 2..).ok_or(heading)?;
        let body = body.split("\n#").next().unwrap_or("");
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: partial."),
            "{heading}: status"
        );
        assert!(body.contains(&format!("]({document})")), "{heading}: link");
        section = section.get(found..).ok_or(heading)?;
    }
    Ok(())
}
