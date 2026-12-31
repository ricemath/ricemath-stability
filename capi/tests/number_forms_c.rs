//! Edge cases of the number forms (2^53 + 1, a denominator of 0, a value above the range of `f32`)
//! and the coverage of docs/number-forms.tsv by the header and the page.
use core::ptr::null_mut;
use ricemath_stability_capi::{
    RmRatio, rm_stability_euler_load, rm_stability_euler_load_f32, rm_stability_euler_load_i64,
    rm_stability_euler_load_ratio,
};
use std::collections::BTreeSet;
use std::path::Path;

const BIG: i64 = 9_007_199_254_740_993;
/// The code of an invalid input at the C argument position 0 (kind 1 + 256 * 1).
const INVALID_AT_FIRST: i32 = 257;

fn read(path: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path))
        .unwrap_or_default()
}

fn whole(e: i64) -> (i32, f64) {
    let mut out = 7.5_f64;
    // SAFETY: out is writable and a null detail is allowed.
    let code = unsafe { rm_stability_euler_load_i64(e, 1, 1, &raw mut out, null_mut()) };
    (code, out)
}

#[test]
fn an_integer_above_2_pow_53_is_an_error_and_2_pow_53_is_exact() {
    assert_eq!(whole(BIG), (INVALID_AT_FIRST, 7.5));
    let mut want = 0.0_f64;
    // SAFETY: want is writable and a null detail is allowed.
    let code = unsafe {
        rm_stability_euler_load(9_007_199_254_740_992.0, 1.0, 1.0, &raw mut want, null_mut())
    };
    assert_eq!(code, 0);
    let (code, got) = whole(9_007_199_254_740_992);
    assert_eq!((code, got.to_bits()), (0, want.to_bits()));
}

#[test]
fn a_ratio_is_rounded_once_and_a_denominator_of_0_is_an_error() {
    let one = RmRatio { num: 1, den: 1 };
    let mut out = 7.5_f64;
    let zero = RmRatio { num: 1, den: 0 };
    // SAFETY: out is writable and a null detail is allowed.
    let code = unsafe { rm_stability_euler_load_ratio(zero, one, one, &raw mut out, null_mut()) };
    assert_eq!((code, out), (INVALID_AT_FIRST, 7.5));
    // A ratio is not an integer: 2^53 + 1 over 1 is rounded one time, to 2^53.
    let big = RmRatio { num: BIG, den: 1 };
    let mut got = 0.0_f64;
    let mut want = 0.0_f64;
    // SAFETY: got is writable and a null detail is allowed.
    let a = unsafe { rm_stability_euler_load_ratio(big, one, one, &raw mut got, null_mut()) };
    // SAFETY: want is writable and a null detail is allowed.
    let b = unsafe {
        rm_stability_euler_load(9_007_199_254_740_992.0, 1.0, 1.0, &raw mut want, null_mut())
    };
    assert_eq!((a, got.to_bits()), (b, want.to_bits()));
}

#[test]
fn an_int32_goes_into_the_i64_form_with_no_loss() {
    let (code, got) = whole(i64::from(i32::MAX));
    let mut want = 0.0_f64;
    // SAFETY: want is writable and a null detail is allowed.
    let plain =
        unsafe { rm_stability_euler_load(2_147_483_647.0, 1.0, 1.0, &raw mut want, null_mut()) };
    assert_eq!((code, got.to_bits()), (plain, want.to_bits()));
}

#[test]
fn a_value_above_the_range_of_f32_is_an_error() {
    // A finite float whose result is above the range of `f32`, and an infinite float (what C makes of 1e39).
    for (e, i) in [(f32::MAX, f32::MAX), (f32::INFINITY, 1.0)] {
        let mut out = 7.5_f32;
        // SAFETY: out is writable and a null detail is allowed.
        let code = unsafe { rm_stability_euler_load_f32(e, i, 1.0, &raw mut out, null_mut()) };
        assert_ne!(code, 0);
        assert_eq!(out.to_bits(), 7.5_f32.to_bits());
    }
}

#[test]
fn each_form_of_the_list_is_in_the_headers_or_its_page_says_why_not() {
    let plain = read("capi/include/ricemath_stability.h");
    let forms = read("capi/include/ricemath_stability_forms.h");
    let page = read("docs/c-api.md");
    let declared = |text: &str, name: &str| text.contains(&format!("int32_t {name}("));
    let table = read("docs/number-forms.tsv");
    let mut bound = BTreeSet::new();
    for line in table.lines().skip(1) {
        let cells: Vec<&str> = line.split('\t').collect();
        let (Some(&function), Some(&f32_cell), Some(&ratio), Some(&integer)) =
            (cells.get(1), cells.get(3), cells.get(5), cells.get(6))
        else {
            continue;
        };
        let name = format!("rm_stability_{function}");
        if !declared(&plain, &name) {
            continue;
        }
        bound.insert(function);
        for (cell, ends, text) in [
            (f32_cell, "_f32", &plain),
            (ratio, "_ratio", &forms),
            (integer, "_i64", &forms),
        ] {
            let full = format!("{name}{ends}");
            if cell == "-" {
                assert!(!declared(text, &full), "{full} must not exist");
                assert!(
                    page.contains(function),
                    "the page must say why {full} is missing"
                );
            } else {
                assert!(declared(text, &full), "{full} is missing");
            }
        }
    }
    assert!(
        bound.len() > 30,
        "the list shows too few functions of the C library: {}",
        bound.len()
    );
}
