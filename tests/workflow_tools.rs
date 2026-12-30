//! Reads the release workflows and checks that each tool a job calls is installed by that job, and that
//! each `$LIB_` name that a job uses is defined in the `env:` block of the file.

use std::fs;
use std::path::Path;

/// One job: its name and its text lines.
fn jobs(text: &str) -> Vec<(String, Vec<&str>)> {
    let mut out: Vec<(String, Vec<&str>)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let is_job = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim_start().starts_with('#');
        if is_job {
            out.push((line.trim().trim_end_matches(':').to_string(), Vec::new()));
        } else if let Some((_, body)) = out.last_mut() {
            body.push(line);
        }
    }
    out
}

fn is_comment(line: &str) -> bool {
    line.trim_start().starts_with('#')
}

/// Names `LIB_*` used (`$LIB_X`, `${LIB_X}`, `env.LIB_X`) in the live lines.
fn used_lib_names(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    for line in text.lines().filter(|l| !is_comment(l)) {
        let mut rest = line;
        while let Some(at) = rest.find("LIB_") {
            let tail = &rest[at..];
            let len = tail
                .find(|c: char| !(c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'))
                .unwrap_or(tail.len());
            let before = rest[..at].chars().last();
            if matches!(before, Some('$' | '{' | '.')) {
                names.push(tail[..len].to_string());
            }
            rest = &tail[len..];
        }
    }
    names
}

fn defined_lib_names(text: &str) -> Vec<String> {
    text.lines()
        .filter(|l| !is_comment(l))
        .filter_map(|l| {
            let t = l.trim_start();
            let key = t.split(':').next()?;
            (key.starts_with("LIB_") && t.contains(':')).then(|| key.to_string())
        })
        .collect()
}

/// Problems found in one workflow text; each names the file.
fn check(name: &str, text: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let defined = defined_lib_names(text);
    for used in used_lib_names(text) {
        if !defined.contains(&used) {
            problems.push(format!("{name}: {used} is used and not defined"));
        }
    }
    for (job, lines) in jobs(text) {
        let live: Vec<&str> = lines.iter().copied().filter(|l| !is_comment(l)).collect();
        let first = |pat: &dyn Fn(&str) -> bool| live.iter().position(|l| pat(l));
        let call_cpanm = |l: &str| l.trim_start().starts_with("cpanm ");
        let install_cpanm = |l: &str| l.contains("apt-get install") && l.contains("cpanminus");
        if let Some(call) = first(&call_cpanm) {
            let ok = first(&install_cpanm).is_some_and(|i| i < call)
                && live
                    .iter()
                    .any(|l| l.contains("PERL5LIB=") && l.contains("GITHUB_ENV"));
            if !ok {
                problems.push(format!(
                    "{name}: job {job} calls cpanm without Install cpanm and PERL5LIB"
                ));
            }
        }
        let call_pytest = |l: &str| l.contains("-m pytest");
        let install_pytest = |l: &str| l.contains("pip install") && l.contains("pytest");
        if let Some(call) = first(&call_pytest) {
            if first(&install_pytest).is_none_or(|i| i >= call) {
                problems.push(format!(
                    "{name}: job {job} calls pytest and no earlier step installs it"
                ));
            }
        }
        let uses_java = |l: &str| {
            let t = l.trim_start();
            t.starts_with("javac ")
                || t.starts_with("java ")
                || t.starts_with("mvn ")
                || t.contains(" mvn ")
        };
        if let Some(call) = first(&uses_java) {
            let setup = |l: &str| l.contains("actions/setup-java@");
            if first(&setup).is_none_or(|i| i >= call) {
                problems.push(format!(
                    "{name}: job {job} uses java and no earlier step is setup-java"
                ));
            }
        }
    }
    problems
}

#[test]
fn release_workflows_install_what_they_call() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if !dir.is_dir() {
        eprintln!("skipped: .github/workflows is not in this package");
        return;
    }
    let mut problems = Vec::new();
    let mut seen = 0;
    for entry in fs::read_dir(&dir).expect("read the workflow folder") {
        let path = entry.expect("folder entry").path();
        if path.extension().is_some_and(|e| e == "yml") {
            let text = fs::read_to_string(&path).expect("read a workflow file");
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            problems.extend(check(&name, &text));
            seen += 1;
        }
    }
    assert!(seen > 0, "no workflow file in {}", dir.display());
    assert!(
        problems.is_empty(),
        "workflow faults:\n{}",
        problems.join("\n")
    );
}

#[test]
fn undefined_lib_name_is_named() {
    let bad = "env:\n  LIB_A: x\njobs:\n  j:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    let found = check("bad.yml", bad);
    assert_eq!(
        found,
        vec!["bad.yml: LIB_B is used and not defined".to_string()]
    );
}

#[test]
fn tool_without_install_is_found() {
    let bad = "jobs:\n  j:\n    steps:\n      - run: |\n          cpanm --notest X\n          python -m pytest\n          mvn -B package\n";
    assert_eq!(check("bad.yml", bad).len(), 3);
    let good = "jobs:\n  j:\n    steps:\n      - run: |\n          sudo apt-get install -y cpanminus\n          echo \"PERL5LIB=x\" >> \"$GITHUB_ENV\"\n      - run: cpanm X\n";
    assert_eq!(check("good.yml", good), Vec::<String>::new());
}
