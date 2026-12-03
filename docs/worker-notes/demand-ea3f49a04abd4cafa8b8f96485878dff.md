Implement optional cgo wrappers for the C API exposed in this checkout.
Write fixture agreement, error isolation and benchmark tests before wrappers.
Keep changes in go/cgo and docs/go.md, plus this required progress record.
Run focused Go checks, benchmark once, then the declared tools/gate.sh gate.
- 2026-12-02T23:53:58Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-ea3f49a04abd4cafa8b8f96485878dff.md.
Tests written first: both precision fixtures, typed errors, eight callers and four benchmarks; next confirm missing implementation fails.
- 2026-12-02T23:55:59Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-ea3f49a04abd4cafa8b8f96485878dff.md, go/cgo/beamscgo_test.go.
Initial test fails with missing wrapper symbols as intended. C static library build started; implementing a shared precision bridge and checked beam descriptors.
Both fixture precisions pass under race detector: 5489/5374 rows, all 5093/4978 successful rows bit-identical. Next lint, explicit search and boundary tests, benchmark and full gate.
Focused lint found four style/complexity findings; corrected them without exceptions. Benchmark run recorded; full gate running. Constructor validation now preserves successful construction when only reactions overflow.
Gate passed Rust/C/Wasm stages, then staticcheck cache writes failed because the default cache is read-only. Rerun uses writable temporary lint caches; no repository config changes.
- 2026-12-03T00:00:29Z launcher: no commit for 60 s; 480 s elapsed. Files changed so far: docs/go.md, docs/worker-notes/demand-ea3f49a04abd4cafa8b8f96485878dff.md, go/cgo/beamscgo.go, go/cgo/beamscgo_test.go, go/cgo/doc.go.
Full gate now passes Go lint and race tests; five cross builds running. Keeping all fixture replays; trimming repeated wrapper text and extra boundary checks to meet row size.
Gate reached GATE GREEN, including all cross builds. Final cleanup shortens repetitive forwarding signatures and safely encodes invalid signed load/support kinds at the C boundary.
Finished: final gate exited 0 with GATE GREEN; race tests, four benchmarks and all five cross builds passed. Equal-bit value rows for launcher commit message: f64 5093, f32 4978 (10071 total), across 10863 replay rows. Only the three cgo files, Go document and required worker notes changed; no git writes performed.
