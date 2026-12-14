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
    // Given README.md, when headings are found, then the sections come in the planned order.
    let mut last = 0;
    for heading in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        let at = position(heading).ok_or(heading)?;
        assert!(at > last, "{heading} is out of order");
        last = at;
    }
    Ok(())
}

#[test]
fn readme_starts_with_languages_line_and_description_before_install() -> Result<(), &'static str> {
    // Given README.md, when its start is read, then the Languages line and a plain description
    // of the library come before Install.
    let install = position("## Install").ok_or("## Install")?;
    let head = README.get(..install).ok_or("head")?;
    let languages = head.find("**Languages:**").ok_or("Languages line")?;
    let description = head
        .find("is a library of small calculations")
        .ok_or("description")?;
    assert!(languages < description);
    assert!(README.contains("## Release notes") && README.contains("2026-12-08"));
    assert!(README.contains("<!-- user-page -->") && README.contains("justanyone.com"));
    for gone in ["## Other languages", "Status: complete", "Factory progress"] {
        assert!(!README.contains(gone), "README.md contains {gone:?}");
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
