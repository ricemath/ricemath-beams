# Methods: superposition (src/superposition.rs)

A span of one `length` with a support pair and a borrowed slice of loads (`Point`, `Couple`, `Distributed`).
The engine adds the effect of each load with singularity (Macaulay) brackets (`src/singularity.rs`).

## LoadedBeam::simple

Same as `LoadedBeam::new` with the supports `SimpleSimple`. It makes the same checks and stores the same data.

## LoadedBeam::new

What the code does: check `length > 0`; for each load check its positions are in `0..=length`, its numbers are
finite, and for a distributed load that `a2 > a1`; store `length`, `supports` and the borrowed `loads`.
The calculation is done later by `reactions` and `at`; this constructor only checks.

Range and errors: `InvalidInput` naming `"length"` or `"loads"`.

Source: Macaulay's singularity functions (a textbook method); no text was read for this crate, and there is
no full derivation of the engine here yet.
