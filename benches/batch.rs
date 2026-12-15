//! Dependency-free batch timings and checks of their documented format.

#[test]
fn measured_table_covers_every_case() -> Result<(), Box<dyn std::error::Error>> {
    // Given the benchmark document, when read, then every function, type and size has three times.
    let doc = std::fs::read_to_string("docs/benchmarks.md")?;
    assert!(doc.contains("cargo test --offline --locked -j 2 --release --bench batch --features simd"));
    assert!(doc.contains("Processor family:") && doc.contains("Compiler:"));
    assert!(doc.contains("| Function | Type | Elements | Scalar loop (ns/element) | Scalar batch (ns/element) | SIMD batch (ns/element) |"));
    let rows: Vec<_> = doc.lines().filter(|s| s.starts_with("| euler_")).collect();
    assert_eq!(rows.len(), 18);
    for name in ["euler_load_batch", "euler_stress_batch", "euler_slenderness_batch"] {
        for ty in ["f32", "f64"] {
            for size in [64, 1000, 100_000] {
                let prefix = format!("| {name} | {ty} | {size} | ");
                let row = rows.iter().find(|s| s.starts_with(&prefix)).ok_or(prefix)?;
                let cells: Vec<_> = row.trim_matches('|').split('|').map(str::trim).collect();
                assert_eq!(cells.len(), 6);
                for cell in cells.iter().skip(3) {
                    let time: f64 = cell.parse()?;
                    assert!(time.is_finite() && time > 0.0);
                }
            }
        }
    }
    Ok(())
}

#[test]
fn readme_explains_simd() -> Result<(), std::io::Error> {
    // Given README.md, when read, then it shows opt-in SIMD and promises unchanged result bits.
    let doc = std::fs::read_to_string("README.md")?;
    assert!(doc.contains("features = [\"simd\"]"));
    assert!(doc.contains("same bits") && doc.contains("off by default"));
    assert!(doc.contains("AVX2") && doc.contains("NEON"));
    assert!(doc.contains("docs/benchmarks.md"));
    Ok(())
}
