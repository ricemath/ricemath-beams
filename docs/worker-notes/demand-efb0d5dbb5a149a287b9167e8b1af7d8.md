Continue the retained continuous-extremes implementation without changing its plan.
Fix generator typing and reduce new function count to the stated budget.
Verify generated data, run focused Rust tests, then run the project gate.
Baseline inspection: both data files exist in this head; retained findings concern generator typing and function count. Focused tests run before edits.
Focused Rust baseline passes all five tests. Consolidated generator helpers and reused formulas.continuous_at_scale; fixed rounded spans to retain four-element tuple types.
Generator now has seven function definitions. Initial oracle replay cannot start: configured oracle interpreter lacks sympy. Checking available local dependencies; no network access.
