//! Repository test: the relative links of README.md and the guide point to files that exist. The files are outside the crate package.
#![cfg(test)]

#[test]
fn readme_and_guide_links_resolve() -> Result<(), Box<dyn core::error::Error>> {
    // Given README.md and every guide page, when each relative link is read, then its file exists.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        files.push(entry?.path());
    }
    let index = std::fs::read_to_string(root.join("docs/guide/index.md"))?;
    let readme = std::fs::read_to_string(root.join("README.md"))?;
    for file in files {
        let text = std::fs::read_to_string(&file)?;
        let dir = file.parent().ok_or("no parent")?;
        for part in text.split("](").skip(1) {
            let target = part.split(')').next().unwrap_or("");
            if target.starts_with("http") || target.starts_with('#') {
                continue;
            }
            let path = target.split('#').next().unwrap_or("");
            assert!(dir.join(path).exists(), "{}: {target}", file.display());
        }
        if let Some(name) = file.file_name().and_then(|n| n.to_str()) {
            if name != "index.md" && file.starts_with(root.join("docs/guide")) {
                assert!(index.contains(&format!("]({name})")), "{name}");
            }
        }
    }
    assert!(readme.contains("docs/guide/index.md"));
    Ok(())
}
