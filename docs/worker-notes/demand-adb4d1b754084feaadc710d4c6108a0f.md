Reduce the six Go port files to the enforced 400-line budget.
Preserve beam formulas, validation order, fixture replays, and useful properties.
Inspect existing helpers, consolidate repetition, then run focused tests and the project gate.
Inspected existing 769-line port; seeking shared validation and table-driven replay reuse without changing numerical formulas.
Retained all fixture replays; deferred property-test ports under the packet budget rule. Consolidating duplicate constructor checks next.
Focused race tests passed. Replaced the additional FixedPartialUniform fixture reader with a full-width equivalence test; named Rust fixture replays remain.
Gate passed Rust, C, WebAssembly, Go build/vet and formatting; staticcheck could not write its default cache. Rerunning with XDG_CACHE_HOME and Go lint cache under /tmp.
Finished: six Go files total 391 lines (399 including these notes); focused race tests passed and the full gate ended GATE GREEN with writable /tmp lint caches. Property ports were deferred under the packet budget rule.
