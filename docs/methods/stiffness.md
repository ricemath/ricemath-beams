# Methods: stiffness method for continuous spans (src/stiffness.rs)

Spans in a row with caller-given loads, each span with its own length, `E` and `I`; the supports are
`NodeSupport` values at the nodes.

## stiffness_solve

Calculates, for each span, the end forces, end moments, end deflections and end slopes.

What the code does: check the spans and supports (`check`); solve for the node displacements
(function `displacements`); for each span build its `SpanSolution` from its two node pairs with `solution`.
The details of the solve are in `displacements`; they are not copied here.

Range and errors: `InvalidInput` and `NoValue` as the checks give them.

Source: the direct stiffness method of structural analysis. No text was read for this crate, and there is no
full derivation yet.

## stiffness_at

Calculates shear, moment, slope and deflection in span `span` at `x`.

What the code does: check the spans and supports, `span < N` and `x` in the span; solve the node
displacements; take the span end solution. The result is the sum of two parts: the beam fixed at both ends
with the span loads (`LoadedBeam` with `FixedFixed`), and the cubic that the node displacements `v1, t1, v2, t2`
give, with `r = x / l`, `q = 1 - r`:
deflection `v1 q^2 (1 + 2 r) + t1 l r q^2 + v2 r^2 (3 - 2 r) - t2 l r^2 q`; slope
`6 r q (v2 - v1) / l + t1 q (1 - 3 r) - t2 r (2 - 3 r)`. The shear and moment parts come from the difference
between the solved end force and moment and the fixed-end values of the loads: moment `base + dM + dV x`.
The result is checked to be finite.

Range and errors: `InvalidInput` for `"span"` and `"x"`; `NoValue`.

Source: as for `stiffness_solve`; no full derivation yet.
