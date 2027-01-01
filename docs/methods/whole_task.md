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

## beam_check_u

Gives each number of the record of `beam_check` with a standard deviation, for measured inputs.

What the code does:
1. Check that each nominal input is finite; run `beam_check` on the nominal values (a plain error is returned).
2. For each input with a standard deviation above 0 and each result, find the slope by central
   differences (`src/numeric_slope.rs`). A slope is accepted only if the slopes from the left and from the
   right and two step widths agree; else the call gives an error and never a wrong number.
3. The standard deviation of a result is the root of the sum of the squares of slope times standard
   deviation (independent inputs, first order). The value is the plain result, bit for bit.
4. A warning names the first input whose two-standard-deviation interval leaves the range of the plain function.

Source: first-order propagation of independent uncertainties; no text was read for this crate; locator missing.
