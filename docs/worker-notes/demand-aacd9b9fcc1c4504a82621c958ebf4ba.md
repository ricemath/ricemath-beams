# Worker notes: BEAMS-MUTANTS-7

Plan: read the code at each missed-mutant site (moving, continuous, overhang, fixed, propped, superposition),
write tests in tests/mutants_7_moving_continuous.rs that fail under each mutation, list the equivalent ones in
docs/mutants/7-moving-continuous.md, then run cargo mutants on the named files (if installed) and tools/gate.sh.
Why: 31 mutants survive the present tests.

- start: reading the code sites.
