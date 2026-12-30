# Methods: the whole check of one beam (src/whole_task.rs)

## beam_check

Gives the reactions, the largest shear, the largest moment and deflection with their positions, the largest
bending stress and the span ratio of one beam of eight standard cases, in one record.

What the code does:
1. Build the beam of the case with the type of the same name (`length`, then `a`, `p` or `w`); a bad input
   gives `InvalidInput` with its name (`span` of the types is reported as `length`).
2. Check `e` and `i` (positive), then `extreme_fibre` (positive).
3. Read the reactions with `Beam::reactions`.
4. Read the extremes with `ClosedFormExtremes::extremes`; for `ProppedPoint` (no closed form) use
   `search_extremes` with no couples.
5. Largest shear: the larger of `|force_a|` (shear at `x = 0`) and `|force_a - load|` (shear just before
   `x = length`), where `load` is the total downward load (`p`, or `w * length`).
6. Stress: `|moment| * extreme_fibre / i`. Span ratio: `length / |deflection|`, `None` for a zero deflection.
7. Each result is checked to be finite (`NoValue` otherwise).

The record is a calculation, not a design check: no permitted stress and no safety factor.

Source: no formula is new; the bending stress `M c / I` is textbook beam theory. No text was read for this
crate; locator missing.
