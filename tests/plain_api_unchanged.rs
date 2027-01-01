//! Plain API compatibility pins. This is a regression baseline, not a numerical oracle.
//!
//! Regenerate deliberately (the test itself never writes a file):
//! `nice -n 10 cargo test --offline --locked -j 2 --test plain_api_unchanged emit_baseline -- --ignored --exact --nocapture | sed -n '/^BEGIN PLAIN API$/,/^END PLAIN API$/{ /^BEGIN PLAIN API$/d; /^END PLAIN API$/d; p; }' > tests/data/plain_api.txt`
//! Run the replay after regeneration and review the diff before accepting a new baseline.

use core::fmt::Write as _;
use ricemath_beams::continuous::continuous_extremes;
use ricemath_beams::fixed::FixedPartialUniform;
use ricemath_beams::influence::{influence_deflection, influence_slope};
use ricemath_beams::overhang::{OverhangBothPoint, OverhangBothUniform};
use ricemath_beams::propped::ProppedPartialUniform;
use ricemath_beams::stiffness::{NodeSupport, StiffnessSpan, stiffness_at, stiffness_solve};
use ricemath_beams::whole_task::{BeamCase, beam_check};
use ricemath_beams::*;
use std::collections::BTreeSet;
use std::path::Path;

// Tokenize declarations, dropping comments and whitespace but preserving token boundaries.
// Bodies are skipped: implementation edits do not change the signature baseline.
fn tokens(source: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut chars = source.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_whitespace() {
            continue;
        }
        if c == '/' && chars.peek() == Some(&'/') {
            chars.next();
            for ch in chars.by_ref() {
                if ch == '\n' {
                    break;
                }
            }
        } else if c == '/' && chars.peek() == Some(&'*') {
            chars.next();
            let mut depth = 1;
            while let Some(ch) = chars.next() {
                if ch == '/' && chars.peek() == Some(&'*') {
                    chars.next();
                    depth += 1;
                } else if ch == '*' && chars.peek() == Some(&'/') {
                    chars.next();
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
            }
        } else if c == '"' {
            let mut s = String::from(c);
            while let Some(ch) = chars.next() {
                s.push(ch);
                if ch == '\\' {
                    if let Some(next) = chars.next() {
                        s.push(next);
                    }
                } else if ch == '"' {
                    break;
                }
            }
            out.push(s);
        } else if c.is_alphanumeric() || c == '_' {
            let mut s = String::from(c);
            while chars
                .peek()
                .is_some_and(|ch| ch.is_alphanumeric() || *ch == '_')
            {
                if let Some(ch) = chars.next() {
                    s.push(ch);
                }
            }
            out.push(s);
        } else {
            out.push(c.to_string());
        }
    }
    out
}

fn group_end(ts: &[String], start: usize, open: &str, close: &str) -> usize {
    let mut depth = 0;
    for (i, t) in ts.iter().enumerate().skip(start) {
        if t == open {
            depth += 1;
        }
        if t == close {
            depth -= 1;
            if depth == 0 {
                return i + 1;
            }
        }
    }
    ts.len()
}

fn joined(ts: &[String], start: usize, end: usize) -> String {
    ts.get(start..end).unwrap_or_default().join(" ")
}

// Recognize source items rather than matching lines: formatting and doc edits are harmless.
fn use_items(ts: &[String], context: &str, out: &mut BTreeSet<String>) {
    if let Some(open) = ts.iter().position(|s| s == "{") {
        let end = group_end(ts, open, "{", "}");
        let prefix = joined(ts, 0, open);
        if let Some(inner) = ts.get(open + 1..end.saturating_sub(1)) {
            for item in inner.split(|s| s == ",").filter(|s| !s.is_empty()) {
                out.insert(format!("rust {context} :: {prefix} {}", item.join(" ")));
            }
        }
    } else {
        out.insert(format!("rust {context} :: {}", ts.join(" ")));
    }
}

fn rust_items(ts: &[String], context: &str, trait_methods: bool, out: &mut BTreeSet<String>) {
    let public_types: BTreeSet<_> = ts
        .windows(3)
        .filter(|w| {
            w.first().is_some_and(|s| s == "pub")
                && w.get(1)
                    .is_some_and(|s| matches!(s.as_str(), "struct" | "enum" | "trait"))
        })
        .filter_map(|w| w.get(2))
        .collect();
    let mut i = 0;
    while let Some(t) = ts.get(i) {
        if t == "#" && ts.get(i + 1).is_some_and(|s| s == "[") {
            i = group_end(ts, i + 1, "[", "]");
            continue;
        }
        let start = i;
        let public = t == "pub" && ts.get(i + 1).is_none_or(|s| s != "(");
        let kind = ts.get(i + usize::from(public)).map_or("", String::as_str);
        let record = public || (trait_methods && matches!(kind, "fn" | "const" | "type"));
        // Find the body or terminator outside argument lists and array types.
        let mut j = i;
        while let Some(s) = ts.get(j) {
            if s == "(" {
                j = group_end(ts, j, "(", ")");
            } else if s == "[" {
                j = group_end(ts, j, "[", "]");
            } else if s == "{" || s == ";" {
                break;
            } else {
                j += 1;
            }
        }
        let header = joined(ts, start, j);
        let body = ts.get(j).is_some_and(|s| s == "{");
        let end = if body {
            group_end(ts, j, "{", "}")
        } else {
            (j + 1).min(ts.len())
        };
        let visible_impl = kind == "impl"
            && ts
                .get(start..j)
                .unwrap_or_default()
                .iter()
                .any(|s| public_types.contains(s));
        if visible_impl || (public && kind == "trait") {
            if kind == "impl" || record {
                out.insert(format!("rust {context} :: {header}"));
            }
            if let Some(inner) = ts.get(j + 1..end.saturating_sub(1)) {
                rust_items(
                    inner,
                    &format!("{context} :: {header}"),
                    kind == "trait" || header.contains(" for "),
                    out,
                );
            }
        } else if record {
            if kind == "use" {
                use_items(ts.get(start..end).unwrap_or_default(), context, out);
            } else if kind == "enum" {
                out.insert(format!("rust {context} :: {}", joined(ts, start, end)));
            } else {
                out.insert(format!("rust {context} :: {header}"));
                if kind == "struct" {
                    // Only public fields: the private representation can evolve.
                    if let Some(inner) = ts.get(j + 1..end.saturating_sub(1)) {
                        for field in inner.split(|s| s == ",") {
                            if field.first().is_some_and(|s| s == "pub") {
                                out.insert(format!(
                                    "rust {context} :: {header} :: {}",
                                    field.join(" ")
                                ));
                            }
                        }
                    }
                }
            }
        }
        i = end;
    }
}

fn c_items(source: &str) -> BTreeSet<String> {
    let ts = tokens(source);
    let mut out = BTreeSet::new();
    for (i, t) in ts.iter().enumerate() {
        // Number forms are checked by the generated C tests; pin the plain API here.
        let form = ["_ratio", "_i64"].iter().any(|suffix| {
            t.strip_suffix(suffix)
                .is_some_and(|base| ts.iter().any(|word| word == base))
        });
        if !form && t.starts_with("rm_beams_") && ts.get(i + 1).is_some_and(|s| s == "(") {
            let end = group_end(&ts, i + 1, "(", ")");
            let start = ts
                .iter()
                .take(i)
                .rposition(|s| matches!(s.as_str(), ";" | "}" | "{"))
                .map_or(0, |n| n + 1);
            out.insert(format!("c {}", joined(&ts, start, end)));
        }
    }
    out
}

fn signatures(root: &Path) -> std::io::Result<BTreeSet<String>> {
    let mut out = BTreeSet::new();
    for entry in std::fs::read_dir(root.join("src"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "rs") {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            rust_items(
                &tokens(&std::fs::read_to_string(&path)?),
                &name,
                false,
                &mut out,
            );
        }
    }
    out.extend(c_items(&std::fs::read_to_string(
        root.join("capi/include/ricemath_beams.h"),
    )?));
    Ok(out)
}

trait Bits: Float {
    fn hex(self) -> String;
}
impl Bits for f64 {
    fn hex(self) -> String {
        format!("{:016x}", self.to_bits())
    }
}
impl Bits for f32 {
    fn hex(self) -> String {
        format!("{:08x}", self.to_bits())
    }
}

// not here: batch_kernel: processor-dependent text, checked by tests/batch.rs::kernel_matches_processor; no numerical bits.
// not here: error_kind: C helper, an error code to a number; no float input.
// not here: error_kind_name: C helper, an error code to a text; no float input.
// not here: kind_name: C helper, gives a text; no float input.
// not here: loaded_at: C name of LoadedBeam::at, which is pinned as `LoadedBeam::at`.
// not here: loaded_extremes: C name of LoadedBeam::extremes, pinned in the same way.
// not here: loaded_reactions: C name of LoadedBeam::reactions, pinned in the same way.
// not here: note_text: C helper, gives a text; no float input.
// not here: status_name: C helper, gives a text; no float input.
// not here: version: C helper, gives a text; no float input.
fn values<T: Bits>(out: &mut BTreeSet<String>, name: &str, case: u32, values: &[T]) {
    let bits = values.iter().map(|v| v.hex()).collect::<Vec<_>>().join(" ");
    out.insert(format!(
        "bits {name} f{} case={case} {bits}",
        T::MANTISSA_DIGITS + if T::MANTISSA_DIGITS == 24 { 8 } else { 11 }
    ));
}
fn response<T: Bits>(out: &mut BTreeSet<String>, name: &str, case: u32, r: Response<T>) {
    values(out, name, case, &[r.shear, r.moment, r.slope, r.deflection]);
}
fn reactions<T: Bits>(out: &mut BTreeSet<String>, name: &str, case: u32, r: Reactions<T>) {
    values(
        out,
        name,
        case,
        &[r.force_a, r.force_b, r.moment_a, r.moment_b],
    );
}
fn extremes<T: Bits>(out: &mut BTreeSet<String>, name: &str, case: u32, r: Extremes<T>) {
    values(
        out,
        name,
        case,
        &[
            r.moment.value,
            r.moment.x,
            r.deflection.value,
            r.deflection.x,
        ],
    );
}
fn beam<T: Bits, B: Beam<T>>(
    out: &mut BTreeSet<String>,
    name: &str,
    case: u32,
    b: &B,
    x: T,
    e: T,
    i: T,
) -> Result<(), Error> {
    values(out, &format!("{name}::length"), case, &[b.length()]);
    reactions(out, &format!("{name}::reactions"), case, b.reactions()?);
    response(out, &format!("{name}::at"), case, b.at(x, e, i)?);
    Ok(())
}

#[derive(Clone, Copy, Debug)]
struct Inputs<T> {
    case: u32,
    l: T,
    a: T,
    p: T,
    w: T,
    x: T,
    e: T,
    i: T,
}

fn closed_results<T: Bits>(out: &mut BTreeSet<String>, input: Inputs<T>) -> Result<(), Error> {
    let Inputs {
        case,
        l,
        a,
        p,
        w,
        x,
        e,
        i,
    } = input;
    let n = T::from_f64;
    macro_rules! pin {
        ($ty:ident, $($arg:expr),+) => {{
            let b = $ty::new($($arg),+)?;
            beam(out, stringify!($ty), case, &b, x, e, i)?;
        }};
    }
    macro_rules! closed {
        ($ty:ident, $($arg:expr),+) => {{
            let b = $ty::new($($arg),+)?;
            beam(out, stringify!($ty), case, &b, x, e, i)?;
            extremes(out, concat!(stringify!($ty), "::extremes"), case, b.extremes(e, i)?);
        }};
    }
    closed!(SimplePoint, l, a, p);
    closed!(SimpleUniform, l, w);
    pin!(SimplePartialUniform, l, n(1.25), n(8.25), w);
    closed!(SimpleTriangular, l, w);
    pin!(SimpleCouple, l, a, p);
    pin!(SimpleEndMoments, l, p, n(-4.5));
    closed!(CantileverPoint, l, a, p);
    closed!(CantileverUniform, l, w);
    closed!(CantileverEndCouple, l, p);
    closed!(CantileverPartialUniform, l, n(1.25), n(8.25), w);
    closed!(CantileverTriangular, l, w);
    closed!(FixedPoint, l, a, p);
    closed!(FixedUniform, l, w);
    pin!(FixedPartialUniform, l, n(1.25), n(8.25), w);
    pin!(ProppedPoint, l, a, p);
    closed!(ProppedUniform, l, w);
    pin!(ProppedPartialUniform, l, n(1.25), n(8.25), w);
    closed!(OverhangPoint, l, n(2.75), p);
    pin!(OverhangUniform, l, n(2.75), w);
    pin!(OverhangBothPoint, n(1.25), l, n(2.75), a, p);
    pin!(OverhangBothUniform, n(1.25), l, n(2.75), w);
    Ok(())
}

fn loaded_results<T: Bits>(out: &mut BTreeSet<String>, input: Inputs<T>) -> Result<(), Error> {
    let Inputs {
        case,
        l,
        a,
        p,
        w,
        x,
        e,
        i,
    } = input;
    let n = T::from_f64;
    let loads = [
        Load::Point { a, p },
        Load::Couple {
            a: n(6.25),
            m: n(2.75),
        },
        Load::Distributed {
            a1: n(1.25),
            a2: n(8.25),
            w1: w,
            w2: n(1.75),
        },
    ];
    beam(
        out,
        "LoadedBeam::simple",
        case,
        &LoadedBeam::simple(l, &loads)?,
        x,
        e,
        i,
    )?;
    for (name, support) in [
        ("simple", Supports::SimpleSimple),
        ("cantilever", Supports::FixedFree),
        ("fixed", Supports::FixedFixed),
        ("propped", Supports::FixedSimple),
    ] {
        let b = LoadedBeam::new(l, support, &loads)?;
        beam(out, &format!("LoadedBeam::new::{name}"), case, &b, x, e, i)?;
    }
    Ok(())
}

fn influence_results<T: Bits>(out: &mut BTreeSet<String>, input: Inputs<T>) -> Result<(), Error> {
    let Inputs {
        case,
        l,
        a,
        p,
        w,
        x,
        e,
        i,
    } = input;
    let n = T::from_f64;
    extremes(
        out,
        "search_extremes",
        case,
        search_extremes(&SimplePoint::new(l, a, p)?, e, i, &[])?,
    );
    values(
        out,
        "influence_reaction_a",
        case,
        &[influence_reaction_a(l, a)?],
    );
    values(
        out,
        "influence_reaction_b",
        case,
        &[influence_reaction_b(l, a)?],
    );
    values(out, "influence_shear", case, &[influence_shear(l, x, a)?]);
    values(out, "influence_moment", case, &[influence_moment(l, x, a)?]);
    values(
        out,
        "influence_deflection",
        case,
        &[influence_deflection(l, x, a, e, i)?],
    );
    values(
        out,
        "influence_slope",
        case,
        &[influence_slope(l, x, a, e, i)?],
    );
    for (name, r) in [
        (
            "moving_max_moment",
            moving_max_moment(l, &[p, w], &[n(2.25)])?,
        ),
        (
            "moving_max_moment_at",
            moving_max_moment_at(l, x, &[p, w], &[n(2.25)])?,
        ),
    ] {
        values(out, name, case, &[r.value, r.section, r.front]);
    }
    Ok(())
}

fn continuous_results<T: Bits>(out: &mut BTreeSet<String>, input: Inputs<T>) -> Result<(), Error> {
    let Inputs {
        case,
        l,
        a,
        p,
        w,
        x,
        e,
        i,
    } = input;
    let n = T::from_f64;
    let spans = [
        SpanLoad { length: l, w, p, a },
        SpanLoad {
            length: n(8.5),
            w: n(1.25),
            p: n(4.75),
            a: n(2.75),
        },
    ];
    for (j, r) in continuous_span_ends(&spans)?.into_iter().enumerate() {
        values(
            out,
            &format!("continuous_span_ends::{j}"),
            case,
            &[r.moment_left, r.moment_right, r.shear_left, r.shear_right],
        );
    }
    for (j, r) in continuous_extremes(&spans, e, i)?.into_iter().enumerate() {
        extremes(out, &format!("continuous_extremes::{j}"), case, r);
    }
    for j in 0..2 {
        response(
            out,
            &format!("continuous_at::{j}"),
            case,
            continuous_at(&spans, j, x, e, i)?,
        );
    }
    Ok(())
}

fn stiffness_results<T: Bits>(out: &mut BTreeSet<String>, input: Inputs<T>) -> Result<(), Error> {
    let Inputs {
        case,
        l,
        a,
        p,
        w,
        x,
        e,
        i,
    } = input;
    let n = T::from_f64;
    let loads = [
        Load::Point { a, p },
        Load::Couple {
            a: n(6.25),
            m: n(2.75),
        },
        Load::Distributed {
            a1: n(1.25),
            a2: n(8.25),
            w1: w,
            w2: n(1.75),
        },
    ];
    let s = StiffnessSpan {
        length: l,
        e,
        i,
        loads: &loads,
    };
    let ss = [s, s];
    let supports = [NodeSupport::Fixed, NodeSupport::Pinned, NodeSupport::Pinned];
    for (j, r) in stiffness_solve(&ss, &supports)?.into_iter().enumerate() {
        reactions(out, &format!("stiffness_solve::{j}::ends"), case, r.ends);
        values(
            out,
            &format!("stiffness_solve::{j}::displacements"),
            case,
            &[r.deflection_a, r.slope_a, r.deflection_b, r.slope_b],
        );
        response(
            out,
            &format!("stiffness_at::{j}"),
            case,
            stiffness_at(&ss, &supports, j, x)?,
        );
    }
    Ok(())
}

fn float_results<T: Bits>(out: &mut BTreeSet<String>, input: Inputs<T>) {
    let case = input.case;
    let k = f64::from(case);
    let n = T::from_f64;
    values(out, "Float::from_f64", case, &[n(1.25 + k)]);
    values(out, "Float::abs", case, &[Float::abs(n(-1.25 - k))]);
    values(out, "Float::sqrt", case, &[Float::sqrt(n(1.25 + k))]);
    values(
        out,
        &format!(
            "Float<f{}>::to_f64",
            T::MANTISSA_DIGITS + if T::MANTISSA_DIGITS == 24 { 8 } else { 11 }
        ),
        case,
        &[Float::to_f64(n(1.25 + k))],
    );
    out.insert(format!(
        "flag Float::is_nan f{} case={case} {}",
        T::MANTISSA_DIGITS,
        Float::is_nan(n(k))
    ));
    out.insert(format!(
        "flag Float::is_finite f{} case={case} {}",
        T::MANTISSA_DIGITS,
        Float::is_finite(n(k))
    ));
}

fn whole_task_results<T: Bits>(out: &mut BTreeSet<String>, input: Inputs<T>) -> Result<(), Error> {
    let check = beam_check(
        input.l,
        BeamCase::SimpleUniform { w: input.w },
        input.e,
        input.i,
        input.a,
    )?;
    reactions(out, "beam_check::reactions", input.case, check.reactions);
    extremes(out, "beam_check::extremes", input.case, check.extremes);
    values(
        out,
        "beam_check::stress",
        input.case,
        &[check.largest_shear, check.stress],
    );
    Ok(())
}

fn results<T: Bits>(out: &mut BTreeSet<String>) -> Result<(), Error> {
    for case in 0..3 {
        let n = T::from_f64;
        let k = f64::from(case);
        let input = Inputs {
            case,
            l: n(10.0 + k),
            a: n(3.0 + k),
            p: n(7.25 + k),
            w: n(2.5 + k),
            x: n(2.25 + 2.5 * k),
            e: n(2100.0 + k),
            i: n(3.25 + k),
        };
        closed_results(out, input)?;
        loaded_results(out, input)?;
        influence_results(out, input)?;
        continuous_results(out, input)?;
        stiffness_results(out, input)?;
        whole_task_results(out, input)?;
        float_results(out, input);
    }
    Ok(())
}

fn current(root: &Path) -> Result<BTreeSet<String>, Box<dyn core::error::Error>> {
    let mut out = signatures(root)?;
    results::<f64>(&mut out)?;
    results::<f32>(&mut out)?;
    Ok(out)
}
fn compare(pinned: &str, actual: &BTreeSet<String>) -> Result<(), String> {
    let missing = pinned
        .lines()
        .filter(|s| !s.is_empty() && !s.starts_with('#'))
        .filter(|s| !actual.contains(*s))
        .collect::<Vec<_>>();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "plain API changed or missing:\n{}",
            missing.join("\n")
        ))
    }
}

#[test]
fn plain_api_unchanged() -> Result<(), Box<dyn core::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let pinned = std::fs::read_to_string(root.join("tests/data/plain_api.txt"))?;
    assert!(!pinned.trim().is_empty(), "baseline must not be empty");
    assert!(
        pinned.lines().any(|s| s.starts_with("c ")),
        "C pins required"
    );
    assert!(
        pinned.lines().any(|s| s.starts_with("bits ")),
        "result pins required"
    );
    compare(&pinned, &current(root)?).map_err(Into::into)
}

#[test]
#[ignore = "explicit baseline generator; stdout only"]
fn emit_baseline() -> Result<(), Box<dyn core::error::Error>> {
    use std::io::Write;
    let mut text = String::from(
        "BEGIN PLAIN API\n# Generated by tests/plain_api_unchanged.rs; see its header for regeneration.\n# Result inputs are defined in results(): three normal cases, both float types.\n",
    );
    for line in current(Path::new(env!("CARGO_MANIFEST_DIR")))? {
        writeln!(text, "{line}")?;
    }
    text.push_str("END PLAIN API\n");
    std::io::stdout().lock().write_all(text.as_bytes())?;
    Ok(())
}

#[test]
fn changed_argument_type_names_function() -> Result<(), Box<dyn core::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let source = std::fs::read_to_string(root.join("src/influence.rs"))?;
    let scratch = source.replacen("span: T", "span: f64", 1);
    assert_ne!(source, scratch, "mutation must change an argument type");
    let mut before = BTreeSet::new();
    let mut after = BTreeSet::new();
    rust_items(&tokens(&source), "influence.rs", false, &mut before);
    rust_items(&tokens(&scratch), "influence.rs", false, &mut after);
    let error = compare(&before.into_iter().collect::<Vec<_>>().join("\n"), &after)
        .err()
        .ok_or("changed argument type was accepted")?;
    assert!(error.contains("influence_reaction_a"), "{error}");
    Ok(())
}

#[test]
fn changed_result_bit_names_function() -> Result<(), Box<dyn core::error::Error>> {
    let mut actual = BTreeSet::new();
    results::<f64>(&mut actual)?;
    let original = actual
        .iter()
        .find(|line| line.starts_with("bits SimplePoint::at f64 case=0 "))
        .cloned()
        .ok_or("SimplePoint::at result missing")?;
    let (prefix, last) = original.rsplit_once(' ').ok_or("no result bits")?;
    let changed = format!("{prefix} {:016x}", u64::from_str_radix(last, 16)? ^ 1);
    let mut scratch = actual.clone();
    assert!(scratch.remove(&original));
    scratch.insert(changed);
    let error = compare(&original, &scratch)
        .err()
        .ok_or("one changed result bit was accepted")?;
    assert!(error.contains("SimplePoint::at"), "{error}");
    Ok(())
}

#[test]
fn missing_function_fails_and_new_function_is_allowed() -> Result<(), Box<dyn core::error::Error>> {
    let mut original = BTreeSet::new();
    rust_items(
        &tokens("pub fn existing(x: f64) -> f64 { x }"),
        "scratch",
        false,
        &mut original,
    );
    let pinned = original.iter().cloned().collect::<Vec<_>>().join("\n");
    let mut extended = original.clone();
    rust_items(
        &tokens("pub fn added(x: f64) -> f64 { x }"),
        "scratch",
        false,
        &mut extended,
    );
    compare(&pinned, &extended)?;
    let error = compare(&pinned, &BTreeSet::new())
        .err()
        .ok_or("missing signature was accepted")?;
    assert!(error.contains("existing"), "{error}");
    Ok(())
}

#[test]
fn changed_c_argument_names_function() -> Result<(), Box<dyn core::error::Error>> {
    let source = "int32_t rm_beams_probe(double x, double *out);";
    let scratch = source.replace("double x", "float x");
    let pinned = c_items(source).into_iter().collect::<Vec<_>>().join("\n");
    let error = compare(&pinned, &c_items(&scratch))
        .err()
        .ok_or("changed C argument was accepted")?;
    assert!(error.contains("rm_beams_probe"), "{error}");
    Ok(())
}

#[test]
fn new_reexport_is_allowed_and_multiline_signatures_are_pinned() -> Result<(), String> {
    let before = "pub use module::{existing}; pub trait Beam<T> { fn at(&self, x: T) -> T; } pub fn many<T, const N: usize>(x: &[T; N]) -> T { body() }";
    let after = before
        .replace("{existing}", "{existing, added}")
        .replace("body()", "different_body()");
    let mut original = BTreeSet::new();
    let mut extended = BTreeSet::new();
    rust_items(&tokens(before), "scratch", false, &mut original);
    rust_items(&tokens(&after), "scratch", false, &mut extended);
    assert!(
        original
            .iter()
            .any(|s| s.contains("fn many") && s.contains("const N : usize"))
    );
    assert!(
        original
            .iter()
            .any(|s| s.contains("fn at") && s.contains("x : T"))
    );
    compare(
        &original.into_iter().collect::<Vec<_>>().join("\n"),
        &extended,
    )
}

#[test]
fn libm_version_is_exact() {
    let manifest =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
            .expect("Cargo.toml is read");
    let line = manifest
        .lines()
        .find(|line| line.trim_start().starts_with("libm"))
        .expect("Cargo.toml names libm");
    assert!(
        line.contains("\"=0.2.16\""),
        "libm must be pinned to =0.2.16, found: {line}"
    );
    assert!(!manifest.contains("force-soft-floats"));
}
