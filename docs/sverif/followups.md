# Open followups after independent recheck (2027-01-01)

F1 remains open at grade B. The report table is the statement-by-statement record;
the old repair tasks are replaced here by the work that is still unproved.
No production fix is requested by this recheck. The task plan and original
criteria in docs/sverif/dod.md remain unchanged.

## Repair evidence and remaining work

- R4-1: closed. `fresh_points_cover_requested_functions`, `fresh_points_f64` and
  `fresh_points_f32` pass. Independently counted 24 continuous_extremes rows per
  precision for N = 1, 2, 3, 5; D2.10 and D2.11 pass. No further row for this group.
- R4-2: open (D2.1–D2.5, D2.7, D2.15). Most original beam types have only six
  section and two reaction rows per precision. Four original influence functions
  have four rows each. Add at least 20 fresh points per type/function/support pair,
  including fixed/propped partial and overhang-both types. Add individual-type
  extremes and all three 1e-6 partial-load cases. Prove per-category counts rather
  than pooled function counts; replay with unchanged spec bounds in both precisions.
- R4-3: open (D2.5, D2.9, D2.13, D2.14, D3.17, D3.18). Add independently evaluated
  fresh route S comparisons for all engine support pairs and moving trains;
  the named large-span/extreme-stiffness and near-support force cases; adjacent
  floats at every required load/support point; and forces at 1.0 and 1.0000001.
  Existing fresh route O replay does not prove those requirements. The generator
  currently exits 1 at import sympy although mpmath 1.3.0 imports successfully.
  Use a permitted oracle environment; no new input is needed to record this limit
  and no NEEDS_INPUT.json request is made by this recheck.
- R4-4: open (D5.11, D5.14–D5.19). Existing C boundary/replay tests prove the
  repaired status/panic statements; tagged cgo tests are rerun independently.
  Still prove the complete cgo/header surface, exact per-binding replay counts,
  the shared 50-fresh-point family table, the shared 20-error table, overflow
  parity and expected/found parity. Read and repair the missing sign/units
  explanation in docs/python.md in a separately authorized documentation task.
- R4-5: open (D1.20, D3.15, D6.2, D6.3, D6.7–D6.9). Resolve the historical
  release-plan/current-scope differences without changing an immutable task plan.
  Prove one two-error order case for each function. Complete per-function units,
  ranges, f32 wording and citations, and disclose the engine dynamic-range limit.
  The spec, function-doc and bibliography checkers pass; 21 registered citation
  gaps remain. No permitted source text or complete derivation in the repository
  currently closes them. A permitted source or full derivation may close a gap;
  another beam library or paid standard cannot be substituted. Do not upgrade an
  unread source to read: direct. D3.24, D6.5 and D6.6 are closed by the documented
  readings and focused tests in the report.
- R4-6: open (D7.2–D7.4, D7.6, D7.8–D7.10). Audit expected expressions across
  all tests and literal spec-bound compliance; independent fixture replay and
  explicitly coarse property checks prove different statements. Complete the B11
  scan, including adjacent floats, near-support and short-partial cases. Reproduce
  the historical omission counts and the numpy-derived k condition. The retained
  5,489/5,374 row counts, k power checks and five MANIFEST hashes pass. Mutation
  reports cover selected subsets, not a complete sweep or an I1–I7 kill matrix;
  obtain complete evidence and audit every surviving equivalent before claiming
  the aggregate bar. No new mutation run is claimed here.

F2: repaired. Named route X/P bounds and explanatory comments are retained;
this closes unexplained tolerances, not every stronger statement in D7.3.
F3: closed. `moving_large_offset_preserves_the_single_axle_peak` proves the exact
single-force value, section and front for the formerly overflowing f32/f64 inputs.
The five moving/mutation binaries pass 30 tests, with none ignored.

Full tools/gate.sh execution and its final GATE GREEN line remain factory
validation for this head; no complete gate result is asserted by this session.
