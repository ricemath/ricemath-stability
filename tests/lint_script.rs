#![cfg(unix)]

//! Test of `tools/lint.sh` in a temporary git repository, with a false linter on a small PATH.
//! The unpacked crate has no `tools/` folder: then the test prints a message and passes.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn run(dir: &Path, program: &str, args: &[&str], path: &str, fail: bool) -> (bool, String) {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .current_dir(dir)
        .env("PATH", path)
        .env("HOME", dir);
    cmd.env_remove("RICEMATH_JS_TOOLS");
    if fail {
        cmd.env("FAKE_LINT_FAIL", "1");
    }
    let out = cmd.output().expect("run command");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success(), text)
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    fs::write(path, text).expect("write");
}

#[test]
fn lint_script_selects_and_reports() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools").join("lint.sh");
    if !root.join("tools").is_dir() {
        println!("no tools folder here: lint script test skipped");
        return;
    }
    let text = fs::read_to_string(&script).expect("tools/lint.sh is missing");
    let tmp = std::env::temp_dir().join(format!("lint-script-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    let repo = tmp.join("repo");
    let bin = tmp.join("bin");
    write(&repo.join("tools").join("lint.sh"), &text);
    write(&repo.join("capi").join("a.c"), "int a;\n");
    write(&repo.join("capi").join("include").join("a.h"), "int a;\n");
    write(&repo.join("wasm").join("a.js"), "var a;\n");
    let fake = "#!/bin/sh\n[ -z \"${FAKE_LINT_FAIL-}\" ]\n";
    for name in ["cc", "c++", "node", "tsc"] {
        write(&bin.join(name), fake);
        Command::new("chmod")
            .arg("+x")
            .arg(bin.join(name))
            .status()
            .expect("chmod");
    }
    let path = format!("{}:/usr/bin:/bin", bin.display());
    let git = |args: &[&str]| {
        let (ok, out) = run(&repo, "git", args, &path, false);
        assert!(ok, "git {args:?}: {out}");
    };
    git(&["init", "-q"]);
    git(&["-c", "user.name=t", "-c", "user.email=t@t", "add", "-A"]);
    git(&[
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "commit",
        "-q",
        "-m",
        "x",
    ]);
    git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);

    // A clean branch names no language.
    let (ok, out) = run(&repo, "sh", &["tools/lint.sh"], &path, false);
    assert!(ok, "{out}");
    assert!(!out.contains("lint:"), "{out}");

    // A new file that is not in git: only this language is linted.
    write(&repo.join("capi").join("new.c"), "int b;\n");
    let (ok, out) = run(&repo, "sh", &["tools/lint.sh"], &path, false);
    assert!(ok, "{out}");
    assert!(out.contains("lint: capi is done"), "{out}");
    assert!(!out.contains("wasm"), "{out}");

    // A finding: exit 1 and the language is named.
    let (ok, out) = run(&repo, "sh", &["tools/lint.sh"], &path, true);
    assert!(!ok, "{out}");
    assert!(out.contains("lint: capi has findings"), "{out}");

    // A tool that is not installed is an error, not a skip.
    let small = tmp.join("small");
    fs::create_dir_all(&small).expect("mkdir");
    for name in [
        "sh", "git", "mktemp", "grep", "sort", "cut", "rm", "cat", "touch", "dirname", "sed",
        "tee", "test",
    ] {
        let found = ["/usr/bin", "/bin"]
            .iter()
            .map(|d| Path::new(d).join(name))
            .find(|p| p.exists());
        if let Some(found) = found {
            std::os::unix::fs::symlink(found, small.join(name)).expect("link");
        }
    }
    let (ok, out) = run(
        &repo,
        "sh",
        &["tools/lint.sh", "wasm"],
        &small.display().to_string(),
        false,
    );
    assert!(!ok, "{out}");
    assert!(out.contains("lint: wasm has findings"), "{out}");
    let _ = fs::remove_dir_all(&tmp);
}
