//! Dependency-free batch timings and checks of their documented format.

#[test]
fn measured_table_covers_every_case() -> Result<(), Box<dyn core::error::Error>> {
    // Given the benchmark document, when read, then every function, type and size has three times.
    let doc = std::fs::read_to_string("docs/benchmarks.md")?;
    assert!(
        doc.contains("cargo test --offline --locked -j 2 --release --bench batch --features simd")
    );
    assert!(doc.contains("Processor family:") && doc.contains("Compiler:"));
    assert!(doc.contains("| Function | Type | Elements | Scalar loop (ns/element) | Scalar batch (ns/element) | SIMD batch (ns/element) |"));
    let rows: Vec<_> = doc.lines().filter(|s| s.starts_with("| euler_")).collect();
    assert_eq!(rows.len(), 18);
    for name in [
        "euler_load_batch",
        "euler_stress_batch",
        "euler_slenderness_batch",
    ] {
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
fn readme_explains_simd() -> Result<(), io::Error> {
    // Given README.md, when read, then it shows opt-in SIMD and promises unchanged result bits.
    let readme = std::fs::read_to_string("README.md")?;
    let doc = readme
        .split("The `simd` feature")
        .nth(1)
        .and_then(|s| s.split("For `no_std`").next())
        .unwrap_or("");
    assert!(doc.contains("features = [\"simd\"]"));
    assert!(doc.contains("same bits") && doc.contains("off by default"));
    assert!(doc.contains("AVX2") && doc.contains("NEON"));
    assert!(doc.contains("docs/benchmarks.md"));
    Ok(())
}

use core::hint::black_box;
use std::io::{self, Write};
use std::time::Instant;

use ricemath_stability::{
    BatchError, Error, Float, batch_force_scalar, batch_kernel, euler_load, euler_load_batch,
    euler_slenderness, euler_slenderness_batch, euler_stress, euler_stress_batch,
};

type Failure = Box<dyn core::error::Error>;

#[derive(Clone, Copy)]
enum Operation {
    Load,
    Stress,
    Slenderness,
}

impl Operation {
    fn name(self) -> &'static str {
        match self {
            Self::Load => "euler_load_batch",
            Self::Stress => "euler_stress_batch",
            Self::Slenderness => "euler_slenderness_batch",
        }
    }

    fn scalar<T: Float>(self, a: T, b: T, c: T) -> Result<T, Error> {
        match self {
            Self::Load => euler_load(a, b, c),
            Self::Stress => euler_stress(a, b),
            Self::Slenderness => euler_slenderness(a, b),
        }
    }

    fn batch<T: Float>(
        self,
        a: &[T],
        b: &[T],
        c: &[T],
        out: &mut [Result<T, Error>],
    ) -> Result<(), BatchError> {
        match self {
            Self::Load => euler_load_batch(a, b, c, out),
            Self::Stress => euler_stress_batch(a, b, out),
            Self::Slenderness => euler_slenderness_batch(a, b, out),
        }
    }
}

fn measure(mut run: impl FnMut() -> Result<(), BatchError>, n: u32) -> Result<f64, Failure> {
    let repeats = (5_000_000 / n).max(1);
    let mut samples = [0.0_f64; 5];
    run()?;
    for sample in &mut samples {
        let start = Instant::now();
        for _ in 0..repeats {
            run()?;
        }
        *sample = start.elapsed().as_secs_f64() * 1e9 / (f64::from(repeats) * f64::from(n));
    }
    samples.sort_by(f64::total_cmp);
    Ok(*samples.get(2).ok_or("missing median")?)
}

fn cases<T: Float>(ty: &str, writer: &mut impl Write) -> Result<(), Failure> {
    for op in [Operation::Load, Operation::Stress, Operation::Slenderness] {
        for n in [64_u32, 1000, 100_000] {
            let input = |base, step| {
                (0..n)
                    .map(|k| T::from_f64(base + f64::from(k % 17) * step))
                    .collect::<Vec<_>>()
            };
            let a = input(200_000.0, 100.0);
            let b = match op {
                Operation::Load => input(1e6, 1000.0),
                Operation::Stress => input(100.0, 0.25),
                Operation::Slenderness => input(250.0, 0.5),
            };
            let c = input(3000.0, 2.0);
            let mut out = vec![Ok(T::ZERO); usize::try_from(n)?];
            let expected: Vec<_> = a
                .iter()
                .zip(&b)
                .zip(&c)
                .map(|((&a, &b), &c)| op.scalar(a, b, c))
                .collect();
            let mut times = [0.0; 3];
            for (mode, time) in times.iter_mut().enumerate() {
                batch_force_scalar(mode == 1);
                let measured = measure(
                    || {
                        let (a, b, c) = (
                            black_box(a.as_slice()),
                            black_box(b.as_slice()),
                            black_box(c.as_slice()),
                        );
                        if mode == 0 {
                            for (o, ((&a, &b), &c)) in out.iter_mut().zip(a.iter().zip(b).zip(c)) {
                                *o = op.scalar(a, b, c);
                            }
                        } else {
                            op.batch(a, b, c, &mut out)?;
                        }
                        black_box(&out);
                        Ok(())
                    },
                    n,
                );
                batch_force_scalar(false);
                *time = measured?;
                for (actual, expected) in out.iter().zip(&expected) {
                    match (actual, expected) {
                        (Ok(x), Ok(y)) => assert_eq!(x.to_f64().to_bits(), y.to_f64().to_bits()),
                        _ => assert_eq!(actual, expected),
                    }
                }
            }
            let [scalar, batch, simd] = times;
            writeln!(
                writer,
                "| {} | {ty} | {n} | {scalar:.3} | {batch:.3} | {simd:.3} |",
                op.name()
            )?;
        }
    }
    Ok(())
}

#[test]
#[ignore = "manual release benchmark; requires an active SIMD kernel"]
fn timings() -> Result<(), Failure> {
    batch_force_scalar(false);
    if batch_kernel() == "scalar" {
        return Err("enable simd on an AVX2 or NEON processor to measure SIMD".into());
    }
    let mut writer = io::stdout().lock();
    writeln!(writer, "Kernel: {}", batch_kernel())?;
    writeln!(
        writer,
        "| Function | Type | Elements | Scalar loop (ns/element) | Scalar batch (ns/element) | SIMD batch (ns/element) |"
    )?;
    writeln!(writer, "|---|---|---:|---:|---:|---:|")?;
    cases::<f32>("f32", &mut writer)?;
    cases::<f64>("f64", &mut writer)
}
