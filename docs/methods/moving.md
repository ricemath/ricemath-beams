# Methods: moving loads (src/moving.rs)

A train of axle forces `axles` with spacings `spacings` crosses a simple span. Axle 0 is at `front`; axle `q`
trails it by the sum of the first `q` spacings. An axle outside `0..=span` carries no load. The moment of
one unit force is the influence value of [influence_moment](influence.md#influence_moment).

## moving_max_moment_at

Calculates the largest bending moment at one `section` over all train positions.

What the code does:
1. Check `span`, `section` (in the span), the train (at least one axle, axles not negative, `len(spacings) = len(axles) - 1`, spacings positive).
2. Candidates: each axle `k` placed at the section (`front = section + offset(k)`).
3. For each candidate, add `p * unit_moment(span, section, x)` for the axles with `0 <= x <= span`.
4. Keep the largest by `keep_best`; check that it is finite.

The largest moment at a section is at a position with one axle on the section, because the moment is a
piecewise linear function of the train position with its kinks where an axle is on the section.
That statement is the idea of the code and is not proved here.

Range and errors: `InvalidInput` for `"span"`, `"section"`, `"axles"`, `"spacings"`; `NoValue`.

Source: derived for this crate and checked by route S; no source was read, and there is no full derivation yet.

## moving_max_moment

Calculates the largest bending moment over all sections and all train positions.

What the code does: for each group of consecutive axles `i..=j` that are on the span together, find the
interval `lo..hi` of `front` in which exactly this group is on the span; with weight `w` and weighted offset sum
`wo` take the centre of gravity `cg = wo / w`; for each axle `k` of the group place the section under axle `k`
with `front = (span + offset(k) + cg) / 2`, clamped to `lo..hi`; evaluate the moment; keep the best.
Groups with `w <= 0` or with `lo > hi` are skipped. An empty result gives zeros.

Range and errors: as for `moving_max_moment_at`, without `"section"`.

Source: derived for this crate and checked by route S; no source was read, and there is no full derivation yet.
