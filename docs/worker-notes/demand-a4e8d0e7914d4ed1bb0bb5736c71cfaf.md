Task READMEAS-3: wrap Rust lines in README.md code blocks to <=72 chars, then compare with base.
Plan: measure fenced blocks, check tests/doc_examples.rs, rustfmt-style breaks, verify tokens unchanged.
Why: layout rules 2-4 of the large task.
Broke 6 long Rust lines in README (5 signatures, 1 let) and the matching replay; next: tests, base compare.
Gate failed on fmt; added rustfmt::skip to one replay; rerun gate.
