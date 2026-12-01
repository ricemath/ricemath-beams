# Release 0.1.0: owner checklist

Version 0.1.0 is prepared but not published. Only the owner performs the first publish. This preparation
keeps `publish = false`; no publish command or tag creation was run.

1. Remove `publish = false` from `Cargo.toml` when ready to publish.
2. Run `tools/gate.sh` (with `nice -n 10`); require exit status 0 and final line `GATE GREEN`.
3. Run `cargo package --offline --locked --list` from a clean checkout and review the package contents.
4. Run `cargo publish --dry-run` and review the result.
5. Run `cargo publish` for the first publication to crates.io.
6. Tag the published revision `v0.1.0`.

## Package contents from the preparation run

Command: `cargo package --offline --locked --list --allow-dirty`.
The list below is its file output, including Cargo-generated entries.

- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-c18dcf4f8f2f459a8c4a3e546e4bb8df.md`
- `examples/validation_report.rs`
- `rust-toolchain.toml`
- `spec/cantilever_end_couple.yaml`
- `spec/cantilever_partial_uniform.yaml`
- `spec/cantilever_point.yaml`
- `spec/cantilever_triangular.yaml`
- `spec/cantilever_uniform.yaml`
- `spec/continuous_at.yaml`
- `spec/continuous_span_ends.yaml`
- `spec/fixed_point.yaml`
- `spec/fixed_uniform.yaml`
- `spec/influence_moment.yaml`
- `spec/influence_reaction_a.yaml`
- `spec/influence_reaction_b.yaml`
- `spec/influence_shear.yaml`
- `spec/loaded_beam.yaml`
- `spec/loaded_beam_supports.yaml`
- `spec/moving_max_moment.yaml`
- `spec/moving_max_moment_at.yaml`
- `spec/overhang_point.yaml`
- `spec/overhang_uniform.yaml`
- `spec/propped_point.yaml`
- `spec/propped_uniform.yaml`
- `spec/search_extremes.yaml`
- `spec/simple_couple.yaml`
- `spec/simple_end_moments.yaml`
- `spec/simple_partial_uniform.yaml`
- `spec/simple_point.yaml`
- `spec/simple_triangular.yaml`
- `spec/simple_uniform.yaml`
- `src/cantilever.rs`
- `src/cantilever_couple.rs`
- `src/cantilever_distributed.rs`
- `src/continuous.rs`
- `src/fixed.rs`
- `src/float.rs`
- `src/influence.rs`
- `src/input.rs`
- `src/lib.rs`
- `src/moving.rs`
- `src/overhang.rs`
- `src/propped.rs`
- `src/search.rs`
- `src/simple.rs`
- `src/simple_distributed.rs`
- `src/simple_moments.rs`
- `src/singularity.rs`
- `src/superposition.rs`
- `src/types.rs`
- `tests/cantilever.rs`
- `tests/cantilever_couple.rs`
- `tests/cantilever_distributed.rs`
- `tests/common/mod.rs`
- `tests/continuous.rs`
- `tests/fixed.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/beams.tsv`
- `tests/fixtures/beams_f32.tsv`
- `tests/fixtures.rs`
- `tests/influence.rs`
- `tests/moving.rs`
- `tests/overhang.rs`
- `tests/propped.rs`
- `tests/replay_guard.rs`
- `tests/search.rs`
- `tests/simple.rs`
- `tests/simple_distributed.rs`
- `tests/simple_moments.rs`
- `tests/superposition.rs`
- `tests/superposition_supports.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/oracle/README.md`
- `tools/oracle/exact.py`
- `tools/oracle/formulas.py`
- `tools/oracle/gen_fixtures.py`

`tests/fixtures/` is included in the package file list.
`tools/` is included in the package file list.
