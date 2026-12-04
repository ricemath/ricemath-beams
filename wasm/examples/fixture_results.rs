//! Native replay of every fixture row through the call dispatcher of the module.
//!
//! Stdout has one tab-separated line for each row: `R`, type, function, what, case, arguments
//! (16 hex digits of `f64::to_bits`, joined by `,`), status, results (hex), error name. The last
//! line is `END <count>`. `wasm/tests/replay.mjs` compares the WebAssembly build with these lines.
#![expect(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::print_stdout,
    clippy::print_stderr,
    clippy::too_many_lines,
    reason = "fixture replay executable: its output is the proof, and a bad fixture row must stop it"
)]

use core::fmt::Write as _;
use std::process::ExitCode;

use ricemath_beams::{Error, Float};
use ricemath_beams_capi::{error_status, fault_of};
use ricemath_beams_wasm::{FUNCTION_NAMES, Fault, call};

const F64_TEXT: &str = include_str!("../../tests/fixtures/beams.tsv");
const F32_TEXT: &str = include_str!("../../tests/fixtures/beams_f32.tsv");
const WHATS: [&str; 5] = ["new", "reactions", "at", "extremes", "value"];

fn numbers(field: &str) -> Vec<f64> {
    if field == "-" {
        return Vec::new();
    }
    field
        .split(',')
        .map(|v| {
            v.parse::<f64>()
                .unwrap_or_else(|e| panic!("bad number {v:?}: {e}"))
        })
        .collect()
}

fn hex(values: &[f64]) -> String {
    if values.is_empty() {
        return "-".to_string();
    }
    let mut text = String::new();
    for (k, v) in values.iter().enumerate() {
        if k > 0 {
            text.push(',');
        }
        write!(text, "{:016x}", v.to_bits()).expect("write to String");
    }
    text
}

fn tag(e: &Error) -> String {
    match e {
        Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
        Error::LengthMismatch { name, .. } => format!("LengthMismatch:{name}"),
        Error::NoValue { .. } => "NoValue".to_string(),
        _ => format!("{e:?}"),
    }
}

fn run<T: Float>(label: &str, text: &str, expected: usize, failed: &mut usize) -> usize {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(
        lines.next(),
        Some("function\twhat\tcase\targs\to\tscale\tk"),
        "{label}: column line"
    );
    let mut count = 0;
    let mut out = Vec::new();
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 7, "{label}: bad row {line:?}");
        let (ctor, tail) = f[3].split_once(';').expect("args with ';'");
        let mut args = numbers(ctor);
        args.extend(numbers(tail));
        let function = FUNCTION_NAMES
            .iter()
            .position(|n| n.to_str() == Ok(f[0]))
            .unwrap_or_else(|| panic!("{label}: unknown function {}", f[0]));
        let what = WHATS
            .iter()
            .position(|w| *w == f[1])
            .unwrap_or_else(|| panic!("{label}: unknown what {}", f[1]));
        let result = call::<T>(
            u32::try_from(function).expect("function number"),
            u32::try_from(what).expect("what code"),
            &args,
            &mut out,
        );
        let (status, results, name, problem) = match (&result, f[4].strip_prefix("err:")) {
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
            (Err(Fault::BadCall(why)), _) => (
                100,
                "-".to_string(),
                "-".to_string(),
                Some(format!("bad call: {why}")),
            ),
            (Ok(()), want) => {
                let bad = if let Some(tag) = want {
                    Some(format!("expected err:{tag}, got values"))
                } else if out.len() != numbers(f[4]).len() {
                    Some(format!(
                        "{} values, the fixture has {}",
                        out.len(),
                        numbers(f[4]).len()
                    ))
                } else if out.iter().any(|v| !v.is_finite()) {
                    Some("a value is not finite".to_string())
                } else {
                    None
                };
                (0, hex(&out), "-".to_string(), bad)
            }
        };
        if let Some(why) = problem {
            *failed += 1;
            eprintln!("{label} {} {} case {}: {why}", f[0], f[1], f[2]);
        }
        let matlab = std::env::args().any(|arg| arg == "--matlab");
        let (code, detail) = if matlab {
            if let Err(Fault::Core(e)) = &result {
                let inputs: &[&str] = match f[0] {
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
                    _ => match f[1] {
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
        println!(
            "R\t{label}\t{}\t{}\t{}\t{}\t{code}\t{results}\t{name}{detail}",
            f[0],
            f[1],
            f[2],
            hex(&args)
        );
        count += 1;
    }
    assert_eq!(count, expected, "{label}: row count");
    count
}

fn main() -> ExitCode {
    let mut failed = 0;
    let total = run::<f64>("f64", F64_TEXT, 5489, &mut failed)
        + run::<f32>("f32", F32_TEXT, 5374, &mut failed);
    println!("END {total}");
    if failed > 0 {
        eprintln!("{failed} rows failed");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
