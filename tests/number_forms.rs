//! Exact input forms preserve plain results, input errors and native f32 evaluation.
mod common;
#[path = "tool_present/mod.rs"]
mod tool_present;

use common::Case;
use ricemath_stability::{
    Error, ExactNumber, Float, Fraction, euler_load_ratio, euler_stress_ratio,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn replay<T: Float>(case: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![ricemath_stability::euler_load(
        case.arg(0),
        case.arg(1),
        case.arg(2),
    )?])
}

fn number_forms_tool(root: &Path, args: &[&str]) -> (bool, String) {
    let output = Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/gen_number_forms.py"))
        .args(args)
        .output();
    match output {
        Ok(run) => (
            run.status.success(),
            String::from_utf8_lossy(&[run.stdout, run.stderr].concat()).into_owned(),
        ),
        Err(error) => (false, error.to_string()),
    }
}

#[test]
fn complete_check_finds_new_function_and_open_cell() {
    // Given a module list, when a function or cell is missing, then complete check identifies it.
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !here.join("tools").is_dir() {
        eprintln!("SKIP: tools/ is not in packaged crate");
        return;
    }
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("number-forms");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("src")).unwrap();
    fs::create_dir_all(root.join("tools")).unwrap();
    fs::copy(
        here.join("tools/gen_number_forms.py"),
        root.join("tools/gen_number_forms.py"),
    )
    .unwrap();
    let source = root.join("src/a.rs");
    fs::write(
        &source,
        "/// `half(1.0)`\npub fn half(x: f64) -> Result<f64, Error> {}\n\npub fn half_u() {}\n",
    )
    .unwrap();
    assert!(number_forms_tool(&root, &["--write", "a"]).0);
    assert_eq!(
        number_forms_tool(&root, &["--check"]),
        (
            true,
            "number forms: ok, 1 modules; without a list: none\n".into()
        )
    );
    let text = fs::read_to_string(&source).unwrap();
    fs::write(
        &source,
        format!("{text}\npub fn twice(x: f64) -> f64 {{}}\n"),
    )
    .unwrap();
    let (ok, message) = number_forms_tool(&root, &["--check"]);
    assert!(!ok && message.contains("a.tsv: is old"), "{message}");
    assert!(number_forms_tool(&root, &["--write", "a"]).0);
    let (ok, message) = number_forms_tool(&root, &["--check"]);
    assert!(
        !ok && message.contains("twice: replace the `?`"),
        "{message}"
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn mixed_exact_inputs_match_plain_bits() {
    // Given mixed exact inputs, when a root export runs, then its bits match the plain call.
    let ratio = euler_load_ratio(200_000_i32, Fraction::new(1, 2).unwrap(), 3_u64).unwrap();
    let plain = ricemath_stability::euler_load(200_000.0_f64, 0.5, 3.0).unwrap();
    assert_eq!(ratio.to_bits(), plain.to_bits());
    let ratio = euler_stress_ratio(200_000_u32, (201_i64, 2_i64)).unwrap();
    let plain = ricemath_stability::euler_stress(200_000.0_f64, 100.5).unwrap();
    assert_eq!(ratio.to_bits(), plain.to_bits());
}

#[test]
fn invalid_exact_inputs_name_the_argument() {
    // Given an invalid ratio or integer, when converted, then the original input name is kept.
    for (e, i, length, expected) in [
        ((1, 0), (1, 1), (1, 1), "e"),
        ((1, 1), (1, 0), (1, 1), "i"),
        ((1, 1), (1, 1), (1, 0), "l_eff"),
    ] {
        assert!(matches!(
            euler_load_ratio(e, i, length),
            Err(Error::InvalidInput { name, .. }) if name == expected
        ));
    }
    assert!(matches!(
        euler_load_ratio(1_i32, 9_007_199_254_740_993_i64, 1_u64),
        Err(Error::InvalidInput { name: "i", .. })
    ));
    assert_eq!(
        euler_load_ratio(-1_i32, 1_u32, 1_i64),
        ricemath_stability::euler_load(-1.0_f64, 1.0, 1.0)
    );
}

#[test]
fn integers_that_f64_cannot_hold_are_refused() {
    // Given exact integer inputs, when converted, then only exactly representable values pass.
    let limit = 9_007_199_254_740_992_i64;
    assert_eq!(limit.to_f64(), Some(9_007_199_254_740_992.0));
    assert_eq!(9_007_199_254_740_993_i64.to_f64(), None);
    assert_eq!(u64::MAX.to_f64(), None);
    assert_eq!(i32::MIN.to_f64(), Some(-2_147_483_648.0));
    assert_eq!(7_u32.to_f64(), Some(7.0));
    assert_eq!(
        (1, 3).to_f64(),
        Fraction::new(1, 3).and_then(Fraction::to_float)
    );
    assert_eq!((1, 0).to_f64(), None);
}

#[test]
fn native_f32_forms_replay_the_original_fixtures() {
    // Given native f32 inputs, when the plain generic form runs, then original fixtures pass.
    common::replay::<f32, _>("euler_load", "-", replay::<f32>);
}

#[test]
fn language_pages_skip_only_declared_generated_forms() {
    // Given generated forms, when language pages read exports, then handwritten names remain.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let generator = root.join("tools/gen_kotlin.py");
    assert!(
        generator.is_file() || !root.join(".git").exists(),
        "missing page generator"
    );
    if !generator.is_file() {
        return;
    }
    let output = Command::new("python3")
        .args([
            "-I",
            "-c",
            r"
import importlib
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path.cwd() / 'tools'))
with tempfile.TemporaryDirectory() as folder:
    root = Path(folder)
    (root / 'src').mkdir()
    names = ['plain', 'plain_ratio', 'plain_f32', 'hand_ratio', 'hand_f32']
    (root / 'src/lib.rs').write_text('pub use sample::{' + ', '.join(names) + '};\n')
    readers = []
    for name in ['gen_kotlin', 'gen_swift', 'gen_php']:
        module = importlib.import_module(name)
        module.ROOT = root
        reader = module.root_functions if name == 'gen_php' else lambda m=module: m.lib_names(root)
        assert reader() == sorted(names), name
        readers.append((name, reader))
    (root / 'src/generated').mkdir()
    (root / 'src/generated/sample.rs').write_text(
        'pub fn plain_ratio() {}\npub fn plain_f32() {}\n'
    )
    for name, reader in readers:
        assert reader() == ['hand_f32', 'hand_ratio', 'plain'], name
",
        ])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
