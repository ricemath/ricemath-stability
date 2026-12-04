//! Native call results for every fixture row, shared by binding replays.
use core::error::Error;
use core::fmt::Write as _;
use ricemath_stability::Float;
use ricemath_stability_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::{self, Write};

macro_rules! fixtures {
    ($run:ident, $out:ident, $count:ident, $folder:literal, $($stem:literal),+ $(,)?) => {
        $(
            $count += $run::<f64>(concat!($stem, ".tsv"), include_str!(concat!("../../tests/", $folder, "/", $stem, ".tsv")), $out)?;
            $count += $run::<f32>(concat!($stem, "_f32.tsv"), include_str!(concat!("../../tests/", $folder, "/", $stem, "_f32.tsv")), $out)?;
        )+
    };
}

fn bits(values: &[f64]) -> Result<String, core::fmt::Error> {
    let mut text = String::new();
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            text.push(',');
        }
        write!(text, "{:016x}", value.to_bits())?;
    }
    if text.is_empty() {
        text.push('-');
    }
    Ok(text)
}

fn replay<T: Float>(file: &str, text: &str, out: &mut impl Write) -> Result<usize, Box<dyn Error>> {
    let mut count = 0;
    let mut lines = text.lines().filter(|line| !line.starts_with('#'));
    if lines.next() != Some("function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx") {
        return Err(format!("{file}: invalid fixture header").into());
    }
    for line in lines {
        let mut columns = line.split('\t');
        let name = columns.next().ok_or("missing function")?;
        let _method = columns.next().ok_or("missing method")?;
        let label = columns.next().ok_or("missing case")?;
        let args = columns
            .next()
            .ok_or("missing args")?
            .split(',')
            .map(str::parse::<f64>)
            .collect::<Result<Vec<_>, _>>()?;
        let _index = columns.next().ok_or("missing index")?;
        let expected = columns.next().ok_or("missing error")?;
        let id = FUNCTION_NAMES
            .iter()
            .position(|s| s.to_bytes() == name.as_bytes())
            .ok_or_else(|| format!("{file}: unknown function {name}"))?;
        let mut results = Vec::new();
        let outcome = call::<T>(u32::try_from(id)?, &args, &mut results);
        let (status, field, error) = match outcome {
            Ok(()) => (0, String::new(), "-".to_owned()),
            Err(Fault::BadCall(reason)) => {
                return Err(format!("{file}: {name} {label}: BadCall {reason}").into());
            }
            Err(fault) => {
                let d = fault.detail();
                let bytes = d
                    .field
                    .iter()
                    .map(|b| b.to_ne_bytes()[0])
                    .take_while(|b| *b != 0)
                    .collect();
                let field = String::from_utf8(bytes)?;
                let error = match d.code & 255 {
                    1 => format!("InvalidInput:{field}"),
                    2 => "NotFinite".to_owned(),
                    3 => "NotConverged".to_owned(),
                    _ => return Err(format!("unexpected status {}", d.code).into()),
                };
                (d.code, field, error)
            }
        };
        if expected != error {
            return Err(format!("{file}: {name} {label}: expected {expected}, got {error}").into());
        }
        let precision = if T::MANTISSA_DIGITS == 53 {
            "f64"
        } else {
            "f32"
        };
        let field = if field.is_empty() { "-" } else { &field };
        writeln!(
            out,
            "R\t{precision}\t{id}\t{file}:{count}:{label}\t{}\t{}\t{status}\t{field}",
            bits(&args)?,
            bits(&results)?
        )?;
        count += 1;
    }
    Ok(count)
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut count = 0;
    let out = &mut out;
    fixtures!(replay, out, count, "fixtures", "cases");
    fixtures!(
        replay,
        out,
        count,
        "data",
        "alignment_inverse",
        "beamcolumn_deflection",
        "beamcolumn_fixed",
        "foundation",
        "ltb_mono",
        "plate_clamped",
        "plate_free",
        "secant_unequal",
        "stepped_column",
        "tangent_modulus"
    );
    writeln!(out, "END {count}")?;
    out.flush()?;
    Ok(())
}
