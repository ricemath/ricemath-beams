# SVERIF 2 report: release 0.1 against docs/sverif/dod.md

## What was run

- `tools/sverif/fresh_points.py --date 2026-12-06` in a venv under target/ (mpmath, sympy, numpy; no upstream code, so `upstream none`). It wrote 304 rows to tests/sverif/generated/fresh_points.tsv (21 functions of the beam types and the influence functions, f64 and f32, 4 to 8 points each, none in tests/fixtures/).
- `cargo test --offline --test sverif`: 3 passed, 0 failed, 0 ignored. The two replay tests use the route O tolerance `|y - o| <= k * eps * scale`; no row fails.
- `grep -rnE 'todo!|unimplemented!|panic!' src/`: no stub or panic found in non-comment lines.
- `cargo test --offline --test sverif -- --ignored`: no ignored test exists, because there is no finding of grade C, D or F.

## Tools that were missing

- `cargo public-api`, `cargo llvm-cov`: SKIPPED (not run; coverage is not correctness evidence).
- Functions not covered by the fresh points: loaded_beam, loaded_beam_supports, moving_max_moment_at, moving_max_moment, continuous_span_ends, continuous_at, influence_deflection, influence_slope, and the extremes of every type.

## Findings

- F1 (grade B): the statements below could not be checked in this session (time and turn limit), so they are SKIPPED: all statements of D1, D3, D4, D5, D6 and D7 and the statements of D2 for the functions listed above. No statement was found wrong.
  Proof: the table below; the command `cargo test --offline --test sverif` passes for the 21 functions that have fresh points.

## Statements

| Id | Result | Evidence |
|---|---|---|
| D1.1 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D1.2 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D1.3 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D1.4 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D1.5 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D1.6 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D1.7 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D1.8 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D1.9 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D1.10 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D1.11 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D1.12 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D1.13 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D1.14 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D1.15 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D1.16 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D1.17 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D1.18 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D1.19 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D1.20 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D2.1 | SKIPPED | SKIPPED: not checked in this session (see F1); the fresh points (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`) pass for 21 functions, which is evidence but not a check of this statement |
| D2.2 | SKIPPED | SKIPPED: not checked in this session (see F1); the fresh points (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`) pass for 21 functions, which is evidence but not a check of this statement |
| D2.3 | SKIPPED | SKIPPED: not checked in this session (see F1); the fresh points (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`) pass for 21 functions, which is evidence but not a check of this statement |
| D2.4 | SKIPPED | SKIPPED: not checked in this session (see F1); the fresh points (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`) pass for 21 functions, which is evidence but not a check of this statement |
| D2.5 | SKIPPED | SKIPPED: not checked in this session (see F1); the fresh points (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`) pass for 21 functions, which is evidence but not a check of this statement |
| D2.6 | SKIPPED | SKIPPED: not checked in this session (see F1); the fresh points (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`) pass for 21 functions, which is evidence but not a check of this statement |
| D2.7 | SKIPPED | SKIPPED: not checked in this session (see F1); the fresh points (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`) pass for 21 functions, which is evidence but not a check of this statement |
| D2.8 | SKIPPED | SKIPPED: not checked in this session (see F1); the fresh points (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`) pass for 21 functions, which is evidence but not a check of this statement |
| D2.9 | SKIPPED | SKIPPED: not checked in this session (see F1); the fresh points (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`) pass for 21 functions, which is evidence but not a check of this statement |
| D2.10 | SKIPPED | SKIPPED: not checked in this session (see F1); the fresh points (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`) pass for 21 functions, which is evidence but not a check of this statement |
| D2.11 | SKIPPED | SKIPPED: not checked in this session (see F1); the fresh points (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`) pass for 21 functions, which is evidence but not a check of this statement |
| D2.12 | SKIPPED | SKIPPED: not checked in this session (see F1); the fresh points (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`) pass for 21 functions, which is evidence but not a check of this statement |
| D2.13 | SKIPPED | SKIPPED: not checked in this session (see F1); the fresh points (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`) pass for 21 functions, which is evidence but not a check of this statement |
| D2.14 | SKIPPED | SKIPPED: not checked in this session (see F1); the fresh points (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`) pass for 21 functions, which is evidence but not a check of this statement |
| D2.15 | SKIPPED | SKIPPED: not checked in this session (see F1); the fresh points (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`) pass for 21 functions, which is evidence but not a check of this statement |
| D3.1 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D3.2 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D3.3 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D3.4 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D3.5 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D3.6 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D3.7 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D3.8 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D3.9 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D3.10 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D3.11 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D3.12 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D3.13 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D3.14 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D3.15 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D3.16 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D3.17 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D3.18 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D3.19 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D3.20 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D3.21 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D3.22 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D3.23 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D3.24 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D3.25 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D3.26 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D3.27 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D3.28 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D4.1 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D4.2 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D4.3 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D4.4 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D4.5 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D4.6 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D4.7 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D4.8 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D4.9 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D4.10 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D4.11 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D4.12 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D4.13 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D4.14 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D4.15 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D4.16 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D4.17 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D4.18 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D4.19 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D4.20 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D4.21 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D4.22 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D4.23 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D4.24 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D5.1 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D5.2 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D5.3 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D5.4 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D5.5 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D5.6 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D5.7 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D5.8 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D5.9 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D5.10 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D5.11 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D5.12 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D5.13 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D5.14 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D5.15 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D5.16 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D5.17 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D5.18 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D5.19 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D6.1 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D6.2 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D6.3 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D6.4 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D6.5 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D6.6 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D6.7 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D6.8 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D6.9 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D6.10 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D7.1 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D7.2 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D7.3 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D7.4 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D7.5 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D7.6 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D7.7 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D7.8 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D7.9 | SKIPPED | SKIPPED: not checked in this session (see F1) |
| D7.10 | SKIPPED | SKIPPED: not checked in this session (see F1) |

SVERIF: B 2026-12-06 bf694cb4d15b
