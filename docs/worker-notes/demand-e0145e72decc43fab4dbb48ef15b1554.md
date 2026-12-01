Implement CantileverEndCouple within the assigned module, test, and spec paths.
Read repository rules, the model implementation, and checked oracle forms first.
Write replay and property tests and establish their missing-type failure before implementation.
Validate the completed implementation with focused Rust tests and tools/gate.sh.
Read the checked couple forms and wrote replay/property tests for both float types; the first focused run fails because CantileverEndCouple is missing, as required. Next implement the checked formulas.
Implemented the constructor, Beam and ClosedFormExtremes with moment factors; both fixture replays and all route P tests pass. Added test-crate documentation to resolve the missing-docs warning before the full gate.
Finished: tools/gate.sh exited 0 with GATE GREEN; standard and no_std host tests, doctests, formatting, Clippy, fixture integrity and spec checks passed. The optional microcontroller build was skipped because its target is not installed. All requested code/tests are complete; fixtures and shared infrastructure were left unchanged.
