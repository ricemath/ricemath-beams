# Methods: continuous beams (src/continuous.rs)

N spans on simple supports, constant stiffness; each span has a length, a uniform load `w` and one point
force `p` at `a`. The end supports carry no moment. Source of the method: the three-moment equation
(Clapeyron); no text of it was read for this crate.

## continuous_span_ends

Calculates the support moments, then the end moments and end shears of each span.

What the code does:
1. Check the spans (`N >= 1`, each length positive, `w` and `p` finite).
2. For each span: `u = w l^3 / 4`; load terms `tl = u + p a b (l + b) / l` and `tr = u + p a b (l + a) / l`, `b = l - a`.
3. For N > 1: build the tridiagonal system of the three-moment equation, diagonal `2 (l[q-1] + l[q])`, off-diagonal `l[q]`,
   right side `-(tr[q-1] + tl[q])`, for the interior supports. Solve it by forward elimination and back substitution
   (the Thomas algorithm). The moments at the two end supports are 0.
4. For each span: `g = (M_right - M_left) / l`, `shear_left = w l / 2 + p (l - a) / l + g`, `shear_right = -(w l / 2 + p a / l) + g`.
5. Any result that is not finite gives `NoValue`.

Range and errors: `InvalidInput` for `"spans"`; `NoValue` for a result that is not finite. No iteration.

Source: derived for this crate and checked by route S (exact piecewise integration). The derivation is not
written out here yet.

## continuous_at

Calculates shear, moment, slope and deflection in span `span` at `x` from its left support.

What the code does: check the spans, `span < N`, then `x`, `e`, `i`; take the end moments of
`continuous_span_ends`; add the results of `SimpleUniform(l, w)`, `SimplePoint(l, a, p)` and
`SimpleEndMoments(l, M_left, M_right)` for shear, moment, slope and deflection; check that the sum is finite.
No branch other than the checks; no iteration.

Range and errors: `InvalidInput` for `"spans"`, `"span"`, `"x"`, `"e"`, `"i"`; `NoValue`.

Source: as for `continuous_span_ends`; no full derivation yet.

## continuous_extremes

Calculates the largest moment and the largest deflection of each span.

What the code does: check the spans and `e`, `i`; get the end moments; for each span build the three simple
beams as above and call `search_extremes` (see [search_extremes](search.md#search_extremes)) with no couples.

Range and errors: as for `continuous_at`.

Source: as for `continuous_span_ends`; no full derivation yet.
