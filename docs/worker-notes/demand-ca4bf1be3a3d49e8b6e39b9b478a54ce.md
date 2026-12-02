Reduce the existing Go row to the enforced 400-line budget.
Preserve all six public beam types and fixture replays; reuse existing helpers.
Check focused Go tests and the configured project gate.
Keep changes within the four Go files plus this required worker note.
Checked the six implementations and replay helper; reducing duplicate validation and test scaffolding to meet 400 lines.
Reduced four Go files from 755 to 390 lines using existing validation/replay helpers and simpler delegation; initial focused race replays passed.
Omitted property ports for budget: properties_f64, properties_f32, moment_derivative, p_derivatives, p_linearity, p_uniform_limits, plus extra both-overhang properties and limits.
Final focused race tests passed; gate reached Go lint but staticcheck cache was read-only, so rerunning with writable temporary caches.
Finished: 390 Go lines (399 including this note); focused race tests passed and the full gate exited zero with GATE GREEN using temporary caches.
