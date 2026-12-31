Implement number input layer; inspect repository shape and adapt API to existing Error and Fraction.
Read project rules; CodeGraph index reports zero files, so use checkout sources directly. Next inspect base files.
- 2026-12-31T12:44:43Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-e0df741cbe1f475ca21c757b5304f9ec.md.
Added number.rs and root exports. Existing input error variants cover failures; shared crate and PyO3 dependency already present. Next compile focused tests and resolve lint.
Focused number unit tests and documentation tests pass; clippy and lint baseline pass. Third-party notice generator ran. Next review precise diff and confirm changed-file scope.
Final checks pass: focused unit tests, all documentation tests, rustfmt check, clippy with warnings denied, lint baseline, and diff check. Full gate was not run because run instructions prohibit it.
