//! Manual scalar timings: `cargo test --release --bench plain_calls -- --ignored --nocapture`.
use core::hint::black_box;
use ricemath_stability::{euler_load, euler_slenderness, euler_stress};
use std::io::{self, Write};
use std::time::Instant;

#[test]
#[ignore = "manual release timings"]
fn timings() -> io::Result<()> {
    let mut output = io::stdout().lock();
    writeln!(output, "| Function | f64 ns/call | f32 ns/call |")?;
    writeln!(output, "|---|---:|---:|")?;
    for name in ["euler_load", "euler_stress", "euler_slenderness"] {
        let mut times = [0.0; 2];
        for (precision, result) in times.iter_mut().enumerate() {
            let mut samples = [0.0; 5];
            for sample in &mut samples {
                let start = Instant::now();
                for _ in 0..1_000_000 {
                    if precision == 0 {
                        let a = black_box(200_000.0_f64);
                        let b = black_box(if name == "euler_slenderness" {
                            250.0
                        } else {
                            100.0
                        });
                        black_box(match name {
                            "euler_load" => euler_load(a, b, black_box(3000.0)),
                            "euler_stress" => euler_stress(a, b),
                            _ => euler_slenderness(a, b),
                        })
                        .map_err(io::Error::other)?;
                    } else {
                        let a = black_box(200_000.0_f32);
                        let b = black_box(if name == "euler_slenderness" {
                            250.0
                        } else {
                            100.0
                        });
                        black_box(match name {
                            "euler_load" => euler_load(a, b, black_box(3000.0)),
                            "euler_stress" => euler_stress(a, b),
                            _ => euler_slenderness(a, b),
                        })
                        .map_err(io::Error::other)?;
                    }
                }
                *sample = start.elapsed().as_secs_f64() * 1000.0;
            }
            samples.sort_by(f64::total_cmp);
            *result = samples
                .get(2)
                .copied()
                .ok_or_else(|| io::Error::other("missing median"))?;
        }
        writeln!(
            output,
            "| {name} | {:.3} | {:.3} |",
            times
                .first()
                .ok_or_else(|| io::Error::other("missing f64"))?,
            times
                .get(1)
                .ok_or_else(|| io::Error::other("missing f32"))?
        )?;
    }
    Ok(())
}
