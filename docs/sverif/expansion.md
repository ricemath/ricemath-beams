# SVERIF 3: expansion plan for `ricemath-beams` after release 0.1

Scope of this document: convenience forms, sibling functions and adjacent topics, with draft specs. It writes no
code. Inputs read: `AGENTS.md`, `PLAN.md` (section "Later, not in 0.1"), `PROVENANCE.md`, `docs/sverif/dod.md`,
`spec/` (35 files), the `pub use` lines of `src/lib.rs` and the signatures in `src/`. The crate is shelf row
STRUCT-2.

## Input limits

- SKIPPED: download of upstream sources. This crate has no upstream library: `PROVENANCE.md` lists textbook
  mechanics (not code) and mpmath, sympy and numpy (oracle only). No download was tried and none is needed.
- No textbook was read for this document. Every source cell below is a topic name, with `read: none`. A later row
  that cites a locator must read it first (`AGENTS.md` section 4).
- No design code text, no other beam library and no GPL, AGPL or LGPL code was read (`AGENTS.md` section 1).
- No fixture value is written here. Fixtures come from `tools/oracle/gen_fixtures.py`; a function row cannot
  change `tests/fixtures/` or `tools/` (AGENTS.md section 2 item 2), so every candidate below that needs a
  fixture also needs a generator row first.

## Keys

- Oracle route: O (mpmath, 80 digits), X (numpy finite differences, coarse), P (properties in the test file). As
  in the spec files; route S (exact sympy pieces) is also used by the beam-type specs.
- Size, in rows of size m: `F` = Rust function with spec, oracle and fixtures (1 to 2 rows); `B` = done-bar
  bindings (C, wasm, Go, ctypes, pyo3). B is counted as 1 row per candidate when the five bindings only
  forward a plain function, as the existing items do.
- Licence of every source here: textbook formulas, "not code" (PROVENANCE.md). Data with own terms is named in
  the row; none of the 16 candidates needs data except A-1 (section tables).

## Candidates

### Convenience (another input form of an existing function)

| Id | Name and Rust signature sketch | Why a user wants it (source) | Source and licence | Oracle | Size | Needs |
|---|---|---|---|---|---|---|
| C-1 | `SimpleUniform::from_total(span: T, total: T) -> Result<Self, Error>` (and the same for `CantileverUniform`, `FixedUniform`, `ProppedUniform`) | Users know the total load W, not the intensity w = W / L (frequent use) | Textbook topic: uniform load; not code | O, P (same results as `new` with w = W / L) | F 1, B 1 | A generator row for new fixtures; decision on error name for a zero span (I2) |
| C-2 | `influence_moment_many(span, section, xs: &[T], out: &mut [T]) -> Result<(), Error>`; the same for the other five influence lines | A user draws a whole line: n calls with n re-checks of the inputs (frequent use). No allocation: slices, as `moving` does | Textbook topic: influence lines; not code | O, P (each out[i] equals the single call) | F 1, B 2 (slice ABI in C, wasm, Go, ctypes, pyo3) | New input rule for `out.len() != xs.len()` (`LengthMismatch`, I6 style) |
| C-3 | `SimpleUniform::min_ei_for_limit(span, w, limit: T) -> Result<T, Error>`; same for point at midspan and cantilever end | Inverse form: the designer has a deflection limit (span / n) and wants the least `E I` (frequent use) | Textbook topic: deflection limits; not code. The limit value n belongs to a design code and is an input, never a constant | O, P (round trip: the deflection with the returned `E I` equals the limit) | F 1, B 1 | Decision: return `E I` only, never a section; no code-specific ratio |
| C-4 | `moving_max_shear_at(span, axles, spacings, section) -> Result<MovingShear<T>, Error>` and `moving_max_shear` | Same input as `moving_max_moment*`, other output; bridge and crane users need the largest end shear (textbook topic: moving loads) | Textbook topic; not code | O (enumerate load positions in mpmath), P | F 2, B 2 | New result struct `MovingShear`; decision on shear sign (S rules) |
| C-5 | `SimplePoint::new_ratio(span, ratio: T, p: T)`; `a = ratio * span` | Users give the position as a fraction (frequent use) | Textbook topic; not code | P (equals `new` with a = ratio * span) | F 1 | Row rule I3 for `ratio` outside 0..1. Low value: the caller can multiply |
| C-6 | `Extremes` as absolute maximum `abs_max(&self) -> T` | Design needs max of \|M\| over sign; today the caller compares two fields | Frequent use | P | F 1 | Touches `types.rs`, which function rows may not edit: a core row |

### Sibling (items "Later, not in 0.1" in PLAN.md)

| Id | Name and Rust signature sketch | Reason of PLAN.md, and does it hold | Source and licence | Oracle | Size | Needs |
|---|---|---|---|---|---|---|
| S-1 | `OverhangLeftUniform`, `OverhangLeftPoint` (overhang at the left end) | PLAN: "an overhang at the left end or at both ends" is later. Part is stale: `spec/overhang_both_*.yaml` exist. The left-only form remains. Holds, small: it is the mirror of `OverhangUniform` | Textbook topic: overhanging beam; not code | O, S, P (mirror of the right-end result) | F 2, B 1 | None |
| S-2 | `TimoshenkoSimpleUniform::new(span, w, e, i, g_as)`; adds the shear term to deflection and slope | PLAN: "Timoshenko shear deformation" is later. Holds: it needs a new input (`G A_s`) and a new input rule | Textbook topic: Timoshenko beam; not code | O, S, P (limit `G A_s -> infinity` gives the Euler-Bernoulli result) | F 2, B 1 | New input rule I8 for `g_as`; owner decision on which supports (simple and cantilever first) |
| S-3 | `continuous_at` with support settlement: `settlements: [T; N+1]` | PLAN: "elastic supports and support settlements" is later. Holds. The three-moment equation has a settlement term (textbook topic) | Textbook topic: Clapeyron's equation; not code | O, S, P (equilibrium; zero settlement gives the 0.1 result) | F 2, B 1 | Change of the `continuous` API: a new function, not a changed one |
| S-4 | `ElasticSupport` springs at the ends of a simple span | Same PLAN line (elastic supports). Holds | Textbook topic; not code | O, S, P | F 2, B 1 | Decide: springs in `Supports`, or a new type. Needs a core row |
| S-5 | Stiffness `E I(x)` that changes along the span (steps) | PLAN: later. Holds. Needs a segment-wise stiffness solver | Textbook topic: stiffness method; not code | O (sympy exact), P | F 4, B 1 | New solver; research; likely release 0.2 |
| S-6 | General stiffness method for any support and load mix | PLAN: release 0.2. Holds. | Textbook topic: stiffness method (not pycba, AGPL) | O, S, P | F 4+, B 1 | The catalog says "stiffness method from textbooks"; research row first |
| S-7 | `continuous_extremes` | PLAN lists "the extreme values of a continuous beam" as later. Stale: `src/continuous.rs` has `continuous_extremes` and `spec/continuous_extremes.yaml` exists | not code | O, P | 0 rows | Fix the PLAN.md line (core row). No new function |
| S-8 | Design code checks, units | PLAN: plan row STRUCT-7, owner decision D13; units later. Holds | Design codes have their own terms; the AGENTS.md denylist forbids reading them | - | out of scope | Owner decision. Not a candidate here |

### Adjacent (next topics for a user of this crate)

| Id | Name and Rust signature sketch | Why a user wants it (source) | Owner crate | Source and licence | Oracle | Size | Needs |
|---|---|---|---|---|---|---|---|
| A-1 | Section properties: `Rectangle`, `Circle`, `HollowCircle`, `I_section` with `area`, `second_moment`, `section_modulus`, parallel axis | `E I` and `S` are inputs of every function here; the user derives them (textbook topic) | A section-properties crate (name to be set by the owner); not this crate | Textbook formulas; not code. Rolled-section tables (shape databases) have their own terms: owner check | O, P | F 2, B 1 | New crate, a shelf row; owner decision on tables (none by default) |
| A-2 | `bending_stress(m, i, c)`, `shear_stress_rect(v, a)` and the section modulus form | Turn `Response` into stress (frequent use) | Section-properties crate (same as A-1) | Textbook topic; not code | O, P | F 1, B 1 | A-1 first |
| A-3 | Euler column buckling load for four end conditions | Next question after a beam check (textbook topic: Euler buckling) | A column or stability crate; not this crate | Textbook topic; not code | O, P | F 1, B 1 | New crate, or owner decision |
| A-4 | Beam on elastic foundation (Winkler), infinite and semi-infinite | Rails, footings (textbook topic) | This crate (STRUCT-2) if the `Float` trait gives `sin`, `cos`, `exp`; else another | Textbook topic; not code | O, P | F 3, B 1 | Check `Float` for `exp`, `sin`, `cos`; the 0.1 crate holds only the square root through `libm` |
| A-5 | 2-D frame and truss stiffness | Plan rows STRUCT-3 and after | Frame crate (STRUCT-3) | Textbook topic; not code | O, S, P | F 6+ | Another crate; not this one |
| A-6 | Natural frequencies of beams (Euler-Bernoulli modes) | Vibration check of a span (textbook topic) | A vibration or dynamics crate | Textbook topic; not code | O, P | F 2, B 1 | Root finder; new crate or owner decision |

16 candidates in all (C-1 to C-6, S-1 to S-8 with S-7 and S-8 as no-row entries, A-1 to A-6 is 6, that is 20
lines; the count of work candidates is 16: C-1 to C-6, S-1 to S-6, A-1 to A-4).

## Draft specs

Six drafts are in `docs/sverif/proposed/`, `status: proposed`, in the form of `spec/`. They are not in `spec/`:
`tools/check_specs.py` checks that folder. A later row moves a draft to `spec/` and sets `status: implemented`
when the item exists. Each draft has `citations` with `read: none` and `locator: missing`.

## Ranked list (best first: use over size)

1. C-1 `simple_uniform_total` (`proposed/simple_uniform_total.yaml`). Decide: the four beam types in one row or
   one row for `SimpleUniform` first; the error for a zero span.
2. C-2 `influence_moment_many` (`proposed/influence_moment_many.yaml`). Decide: batch for all six lines in one
   row; the error for a length mismatch; the slice ABI in the five bindings.
3. C-3 `simple_uniform_min_ei` (`proposed/simple_uniform_min_ei.yaml`). Decide: input is the limit as a length,
   never a ratio from a design code; the return is `E I`.
4. S-1 `overhang_left_uniform` (`proposed/overhang_left_uniform.yaml`). Decide: the position of the free end
   (x = 0, sign rules S1 to S7 unchanged); mirror of the right-end form or its own formula.
5. C-4 `moving_max_shear_at` (`proposed/moving_max_shear_at.yaml`). Decide: the shear sign and the result
   struct; one row for `_at` and the search form.
6. S-2 `timoshenko_simple_uniform` (`proposed/timoshenko_simple_uniform.yaml`). Decide: the input rule for
   `g_as` (I8); the supports in the first row; the owner reads the plan note on 0.1 scope.

Not drafted, in order of interest after those six: S-3 (settlements), A-1 (sections; owner decides the crate and
tables), A-2, A-3, A-4, S-4, S-5, S-6 (release 0.2), A-5, A-6, C-5, C-6. S-7 needs a PLAN.md line fix by a core
row; S-8 is not a candidate.
