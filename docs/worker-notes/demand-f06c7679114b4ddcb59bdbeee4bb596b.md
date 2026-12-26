Plan: replace local `Measured` in src/uncertain.rs with `num_core::measured::Measured`; keep local Uncertain, Warning, UncertainError.
1. Cargo.toml dep + patch, Cargo.lock, python/pyo3 patch, AGENTS.md exception.
2. Local Float gets MeasuredFloat supertrait; add From<shared error> for local error; value()/std_dev() reads.
3. tools/check_core_snapshot.py and gate step; tests/shared_measured.rs; docs.
- run start: read measured.rs, uncertain.rs; vendor snapshot present.
- edited src/uncertain*.rs, float.rs, Cargo; next influence.rs, build, tests, tools, docs
- code done+tests pass; tools/check_core_snapshot.py + gate step added; next: package check, AGENTS.md, docs, doc example scratch builds
- docs, changelog, AGENTS done; verifying guide Rust example + clippy
- final: tests+clippy green, pyo3 lock updated; done
