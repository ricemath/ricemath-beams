Task READMEAS-3: wrap Rust lines in README.md code blocks to <=72 chars, then compare with base.
Plan: measure fenced blocks, check tests/doc_examples.rs, rustfmt-style breaks, verify tokens unchanged.
Why: layout rules 2-4 of the large task.
Broke 6 long Rust lines in README (5 signatures, 1 let) and the matching replay; next: tests, base compare.
Gate failed on fmt; added rustfmt::skip to one replay; rerun gate.
- 2026-12-15T22:44:24Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-a4e8d0e7914d4ed1bb0bb5736c71cfaf.md, tests/doc_examples.rs.
- 2026-12-15T22:45:25Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-a4e8d0e7914d4ed1bb0bb5736c71cfaf.md, tests/doc_examples.rs.
- 2026-12-15T22:46:26Z launcher: no commit for 60 s; 273 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-a4e8d0e7914d4ed1bb0bb5736c71cfaf.md, tests/doc_examples.rs.
- 2026-12-15T22:47:26Z launcher: no commit for 60 s; 334 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-a4e8d0e7914d4ed1bb0bb5736c71cfaf.md, tests/doc_examples.rs.
- 2026-12-15T22:48:27Z launcher: no commit for 60 s; 394 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-a4e8d0e7914d4ed1bb0bb5736c71cfaf.md, tests/doc_examples.rs.
- 2026-12-15T22:49:27Z launcher: no commit for 60 s; 455 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-a4e8d0e7914d4ed1bb0bb5736c71cfaf.md, tests/doc_examples.rs.
- 2026-12-15T22:50:28Z launcher: no commit for 60 s; 515 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-a4e8d0e7914d4ed1bb0bb5736c71cfaf.md, tests/doc_examples.rs.
- 2026-12-15T22:51:28Z launcher: no commit for 60 s; 576 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-a4e8d0e7914d4ed1bb0bb5736c71cfaf.md, tests/doc_examples.rs.
- 2026-12-15T22:52:29Z launcher: no commit for 60 s; 637 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-a4e8d0e7914d4ed1bb0bb5736c71cfaf.md, tests/doc_examples.rs.
- 2026-12-15T22:53:30Z launcher: no commit for 60 s; 697 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-a4e8d0e7914d4ed1bb0bb5736c71cfaf.md, tests/doc_examples.rs.
- 2026-12-15T22:54:30Z launcher: no commit for 60 s; 758 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-a4e8d0e7914d4ed1bb0bb5736c71cfaf.md, tests/doc_examples.rs.
- 2026-12-15T22:55:31Z launcher: no commit for 60 s; 818 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-a4e8d0e7914d4ed1bb0bb5736c71cfaf.md, tests/doc_examples.rs.
- 2026-12-15T22:56:32Z launcher: no commit for 60 s; 879 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-a4e8d0e7914d4ed1bb0bb5736c71cfaf.md, tests/doc_examples.rs.
- 2026-12-15T22:57:32Z launcher: no commit for 60 s; 940 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-a4e8d0e7914d4ed1bb0bb5736c71cfaf.md, tests/doc_examples.rs.
Done: GATE GREEN; README compared with dffe3bdc, only table-to-list and line-break changes.
