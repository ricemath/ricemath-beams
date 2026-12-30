# Methods: bounded search for extremes (src/search.rs)

## search_extremes

Calculates the moment with the largest absolute value and the deflection with the largest absolute value of any
beam that has the `Beam` trait, with the positions `x` where they occur.

What the code does:
1. Check `e` and `i` (positive); check each couple position is in `0..=length`.
2. Split the beam into `PANELS = 64` equal panels. Evaluate the beam at each panel end.
3. In each panel, for the shear and for the slope: if the value changes sign between the two ends, bisect
   (at most `STEPS = 200` halvings; stop when the middle point is no longer strictly between the ends) to
   find the zero. A zero of the shear is a candidate for the moment extreme; a zero of the slope is a candidate
   for the deflection extreme. Both ends of the last bracket are offered as candidates.
4. At each couple position `c` offer the beam value at `c` and, when `c > 0`, at `c * (1 - EPSILON)`, because
   the moment jumps there.
5. A candidate replaces the best when its absolute value is larger, or equal with a smaller `x`.
6. The result is checked to be finite (`NoValue` otherwise).

Range and errors: `InvalidInput` for `"e"`, `"i"`, `"couples"`; `NoValue`; errors of `Beam::at` pass through.

Source: design point B8 of `PLAN.md`; the algorithm was written for this crate and is a bracketing search by
bisection. No text on bisection was read for this crate, and the claim that 64 panels find every extreme of the
supported beams is not proved here.
