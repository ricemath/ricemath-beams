//! Native replay of every fixture row through the call dispatcher of the module.
//!
//! Stdout has one tab-separated line for each row: `R`, type, function, what, case, arguments
//! (16 hex digits of `f64::to_bits`, joined by `,`), status, results (hex), error name. The last
//! line is `END <count>`. `wasm/tests/replay.mjs` compares the WebAssembly build with these lines.
use core::fmt::Write as _;
use std::io::{self, Write as _};
use std::process::ExitCode;

use ricemath_beams::{Error, Float};
use ricemath_beams_capi::{error_status, fault_of};
use ricemath_beams_wasm::{FUNCTION_NAMES, Fault, call};

const F64_TEXT: &str = include_str!("../../tests/fixtures/beams.tsv");
const F32_TEXT: &str = include_str!("../../tests/fixtures/beams_f32.tsv");
const WHATS: [&str; 5] = ["new", "reactions", "at", "extremes", "value"];

fn numbers(field: &str) -> Result<Vec<f64>, String> {
    if field == "-" {
        return Ok(Vec::new());
    }
    field
        .split(',')
        .map(|v| {
            v.parse::<f64>()
                .map_err(|e| format!("bad number {v:?}: {e}"))
        })
        .collect()
}

fn hex(values: &[f64]) -> Result<String, core::fmt::Error> {
    if values.is_empty() {
        return Ok("-".to_string());
    }
    let mut text = String::new();
    for (k, v) in values.iter().enumerate() {
        if k > 0 {
            text.push(',');
        }
        write!(text, "{:016x}", v.to_bits())?;
    }
    Ok(text)
}

fn tag(e: &Error) -> String {
    match e {
        Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
        Error::LengthMismatch { name, .. } => format!("LengthMismatch:{name}"),
        Error::NoValue { .. } => "NoValue".to_string(),
        _ => format!("{e:?}"),
    }
}

type Outcome = (i32, String, String, Option<String>);

fn outcome(
    result: &Result<(), Fault>,
    oracle: &str,
    out: &[f64],
) -> Result<Outcome, Box<dyn core::error::Error>> {
    let summary = match (result, oracle.strip_prefix("err:")) {
        (Err(Fault::Core(e)), Some(want)) => {
            let got = tag(e);
            let bad = (got != want).then(|| format!("expected err:{want}, got {got}"));
            let name = match e {
                Error::InvalidInput { name, .. } | Error::LengthMismatch { name, .. } => *name,
                _ => "-",
            };
            (error_status(e), "-".to_string(), name.to_string(), bad)
        }
        (Err(Fault::Core(e)), None) => {
            let name = match e {
                Error::InvalidInput { name, .. } | Error::LengthMismatch { name, .. } => *name,
                _ => "-",
            };
            (
                error_status(e),
                "-".to_string(),
                name.to_string(),
                Some(format!("error {e}")),
            )
        }
        (Err(Fault::Uncertain(_)), _) => (
            100,
            "-".to_string(),
            "-".to_string(),
            Some("unexpected uncertain call".to_string()),
        ),
        (Err(Fault::BadCall(why)), _) => (
            100,
            "-".to_string(),
            "-".to_string(),
            Some(format!("bad call: {why}")),
        ),
        (Ok(()), want) => {
            let bad = if let Some(tag) = want {
                Some(format!("expected err:{tag}, got values"))
            } else if out.len() != numbers(oracle)?.len() {
                Some(format!(
                    "{} values, the fixture has {}",
                    out.len(),
                    numbers(oracle)?.len()
                ))
            } else if out.iter().any(|v| !v.is_finite()) {
                Some("a value is not finite".to_string())
            } else {
                None
            };
            (0, hex(out)?, "-".to_string(), bad)
        }
    };
    Ok(summary)
}

fn details(
    result: &Result<(), Fault>,
    function: &str,
    what: &str,
    status: i32,
    matlab: bool,
) -> (i32, String) {
    let (code, detail) = if matlab {
        if let Err(Fault::Core(e)) = result {
            let inputs: &[&str] = match function {
                "influence_reaction_a" | "influence_reaction_b" => &["span", "load_x"],
                "influence_shear" | "influence_moment" => &["span", "section", "load_x"],
                "moving_max_moment" => {
                    &["span", "axles", "axle_count", "spacings", "spacing_count"]
                }
                "moving_max_moment_at" => &[
                    "span",
                    "section",
                    "axles",
                    "axle_count",
                    "spacings",
                    "spacing_count",
                ],
                "continuous_at" => &["spans", "n", "span", "x", "e", "i"],
                "continuous_span_ends" => &["spans", "n"],
                _ => match what {
                    "at" => &["beam", "x", "e", "i"],
                    "extremes" => &["beam", "e", "i"],
                    _ => &["beam"],
                },
            };
            let d = fault_of(e, inputs).detail();
            let text = |a: &[core::ffi::c_char]| -> String {
                a.iter()
                    .take_while(|v| **v != 0)
                    .map(|v| char::from(v.to_ne_bytes()[0]))
                    .collect()
            };
            (
                d.code,
                format!(
                    "\t{}\t{}\t{}\t{}\t{}",
                    text(&d.field),
                    text(&d.reason),
                    d.set,
                    d.expected,
                    d.found
                ),
            )
        } else {
            (status, "\t\t\t0\t0\t0".to_string())
        }
    } else {
        (status, String::new())
    };
    (code, detail)
}

fn run<T: Float>(
    label: &str,
    text: &str,
    expected: usize,
    failed: &mut usize,
    output: &mut impl io::Write,
    errors: &mut impl io::Write,
    matlab: bool,
) -> Result<usize, Box<dyn core::error::Error>> {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    if lines.next() != Some("function\twhat\tcase\targs\to\tscale\tk") {
        return Err(format!("{label}: column line").into());
    }
    let mut count = 0;
    let mut out = Vec::new();
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        let [function_name, what_name, case, args_field, oracle, _, _] = f.as_slice() else {
            return Err(format!("{label}: bad row {line:?}").into());
        };
        let (ctor, tail) = args_field.split_once(';').ok_or("args with ';'")?;
        let mut args = numbers(ctor)?;
        args.extend(numbers(tail)?);
        let function = FUNCTION_NAMES
            .iter()
            .position(|n| n.to_str() == Ok(*function_name))
            .ok_or_else(|| format!("{label}: unknown function {function_name}"))?;
        let what = WHATS
            .iter()
            .position(|w| w == what_name)
            .ok_or_else(|| format!("{label}: unknown what {what_name}"))?;
        let result = call::<T>(
            u32::try_from(function)?,
            u32::try_from(what)?,
            &args,
            &mut out,
        );
        let (status, results, name, problem) = outcome(&result, oracle, &out)?;
        if let Some(why) = problem {
            *failed += 1;
            writeln!(
                errors,
                "{label} {function_name} {what_name} case {case}: {why}"
            )?;
        }
        let (code, detail) = details(&result, function_name, what_name, status, matlab);
        writeln!(
            output,
            "R\t{label}\t{function_name}\t{what_name}\t{case}\t{}\t{code}\t{results}\t{name}{detail}",
            hex(&args)?
        )?;
        count += 1;
    }
    if count != expected {
        return Err(format!("{label}: row count {count}, expected {expected}").into());
    }
    Ok(count)
}

fn replay(
    output: &mut impl io::Write,
    errors: &mut impl io::Write,
    matlab: bool,
) -> Result<bool, Box<dyn core::error::Error>> {
    let mut failed = 0;
    let total = run::<f64>("f64", F64_TEXT, 5489, &mut failed, output, errors, matlab)?
        + run::<f32>("f32", F32_TEXT, 5374, &mut failed, output, errors, matlab)?;
    writeln!(output, "END {total}")?;
    if failed > 0 {
        writeln!(errors, "{failed} rows failed")?;
    }
    Ok(failed == 0)
}

fn main() -> ExitCode {
    let matlab = std::env::args().any(|arg| arg == "--matlab");
    let mut output = io::stdout().lock();
    let mut errors = io::stderr().lock();
    match replay(&mut output, &mut errors, matlab) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            let _ = writeln!(errors, "{error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{hex, numbers, run};

    const HEADER: &str = "function\twhat\tcase\targs\to\tscale\tk\n";

    // Given malformed fixture input, when replayed, then it fails without emitting a row.
    #[test]
    fn rejects_malformed_fixture_rows() {
        for body in [
            "unknown\tnew\t1\t-;-\terr:NoValue\t-\t-\n",
            "simple_point\tunknown\t1\t-;-\terr:NoValue\t-\t-\n",
            "simple_point\tnew\t1\tmissing-separator\terr:NoValue\t-\t-\n",
            "short\trow\n",
            "simple_point\tnew\t1\tnot-a-number;-\terr:NoValue\t-\t-\n",
        ] {
            let mut output = Vec::new();
            let mut errors = Vec::new();
            assert!(
                run::<f64>(
                    "f64",
                    &(HEADER.to_string() + body),
                    1,
                    &mut 0,
                    &mut output,
                    &mut errors,
                    false
                )
                .is_err()
            );
            assert_eq!(output, []);
        }
    }

    // Given an invalid header or row count, when replayed, then validation fails.
    #[test]
    fn rejects_bad_header_and_count() {
        for text in ["", "wrong\n", HEADER] {
            assert!(
                run::<f64>(
                    "f64",
                    text,
                    1,
                    &mut 0,
                    &mut Vec::new(),
                    &mut Vec::new(),
                    false
                )
                .is_err()
            );
        }
    }

    // Given signed zeros and finite values, when encoded, then their exact bits are retained.
    #[test]
    fn preserves_number_bits() {
        let values = numbers("0,-0,1").unwrap();
        assert_eq!(
            hex(&values).unwrap(),
            "0000000000000000,8000000000000000,3ff0000000000000"
        );
        assert_eq!(numbers("-").unwrap(), []);
        assert_eq!(hex(&[]).unwrap(), "-");
        assert!(numbers("invalid").is_err());
    }
}
