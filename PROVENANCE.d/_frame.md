# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| Textbook mechanics: Euler-Bernoulli beam theory, singularity (Macaulay) functions, superposition, Maxwell-Betti reciprocity, the three-moment equation (Clapeyron), influence lines | as published in the standard textbooks | not code | text | the formulas; no textbook was read for the seed (`read: none` in every spec). Each formula was derived for this crate and checked by route S |
| libm | 0.2.16 | MIT; per-file notices retained | `src/math/sqrt.rs`, `src/math/generic/sqrt.rs` and required support code | Ada square root port; licence checked in the offline crate `LICENSE.txt` |
| mpmath | 1.3.0 | BSD-3-Clause | documentation | route O, imported by `tools/oracle/gen_fixtures.py` |
| sympy | 1.14.0 | BSD-3-Clause | documentation | route S: exact rational piecewise integration, imported by `tools/oracle/exact.py` |
| numpy | 2.3.5 | BSD-3-Clause | documentation | float64 and float32 evaluation of the checked forms (factor k), route X (finite differences) |
<!-- parts -->

There is no independent package route. No other beam, frame or finite element library was read, installed or
run for this repository, so no fixture value comes from such a library. The independent check is route S: a
calculation inside the generator that does not use the closed form of the case.

Do not read (owner rule, see `AGENTS.md`): the source of any other beam, frame or finite element library
(`pycba` is AGPL; the plan row forbids it), Numerical Recipes (any edition, also its code), other GPL, AGPL or
LGPL code, the source of Boost, the text of a design code. Their existence may be named; their text and code
may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any other beam library, of any
LGPL, GPL or AGPL library, of Numerical Recipes or of Boost while writing this repository.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
