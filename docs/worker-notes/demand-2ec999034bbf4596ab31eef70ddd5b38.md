This task applies lint standard v1 to the existing crate and gate.
I will preserve numerical behavior, fixture data, dependencies, and the current branch.
I will add policy checks and mutation self-tests, then run the project gate.
Exceptions will be explicit, reasoned, and counted in the requested baseline.
- 2026-12-01T06:00:26Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: .cargo/config.toml, Cargo.toml, docs/worker-notes/demand-2ec999034bbf4596ab31eef70ddd5b38.md, src/input.rs, src/lib.rs, src/types.rs, tests/cantilever.rs, tests/cantilever_couple.rs, tests/cantilever_distributed.rs, tests/common/mod.rs, tests/fixed.rs, tests/moving.rs.
The initial policy test failed on missing workspace tables as expected. Added fixed configurations and the policy checker; Clippy automatic fixes completed without changing fixture sources.
Clippy findings are narrowed to explicit exceptions and mechanical fixes. Added future C/JavaScript steps with safe skips when their directories do not exist.
Mechanical Rust fixes preserve arithmetic and replace redundant trait-object casts with typed arrays. Shared-test dead-code expectations are attached only to affected module declarations.
The first gate caught pre-existing oracle noqa comments. Removed only comments, verified identical Python ASTs, and executed the generator manifest writer to refresh source hashes without rewriting fixture values. Full oracle packages are absent on this host.
The complete gate now ends GATE GREEN, including both Rust feature modes, doctests, the installed embedded target, and all five lint steps. The baseline total is 28; Cargo.lock and both fixture data files match the initial checkout byte for byte.
Reviewed the full diff against the initial checkout. Added mutation coverage for nested allow attributes, missing reasons, stale baselines, configuration drift, and suppression markers; narrowed moving-load exceptions to individual functions.
Final verification: the enhanced checker rejects all 12 mutations, its clean-copy test passes, and the full gate again ends GATE GREEN. Baseline total: 28 exceptions. Cargo.lock and fixture data remain byte-identical; only generator source hashes changed in MANIFEST. No git writes, publication, or deployment were performed.
