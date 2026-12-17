Plan: add stiffness_solve/stiffness_at to the Ada crate (native port of src/stiffness.rs) and the Perl dist
(FFI over capi rm_beams_stiffness_*), with tests replaying tests/data/stiffness.tsv for Rust agreement.
Why: x42 doc lists both as built; Ada and Perl lack them.
