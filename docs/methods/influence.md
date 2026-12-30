# Methods: influence lines of a simple span (src/influence.rs)

Supports: A at `x = 0`, B at `x = span`. A unit downward force stands at `load_x`. A support force is
positive upward (S3); a positive moment sags (S5). Every function checks `span > 0` and the positions
in `0..=span` first, and answers `NoValue` when the result is not finite (I7).

## influence_reaction_a

Calculates the upward force of support A for a unit force at `load_x` (no unit: force per force).

Equation: `R_A = (span - load_x) / span`.

### Derivation

Start from static equilibrium of the span with the unit force `1` at `load_x`. Moments about B (positive
counter-clockwise, force `R_A` up at distance `span` from B, unit force down at distance `span - load_x`):
`R_A * span - 1 * (span - load_x) = 0`. So `R_A = (span - load_x) / span`.

### Steps in the code

1. Check `span` (positive, finite) and `load_x` (in `0..=span`).
2. One subtraction and one division. No branch, no series, no iteration.

Range and errors: `InvalidInput` for `"span"` or `"load_x"`; `NoValue` when the result is not finite.

## influence_reaction_b

Calculates the upward force of support B for a unit force at `load_x`.

Equation: `R_B = load_x / span`.

### Derivation

Vertical equilibrium gives `R_A + R_B = 1`. With `R_A` from [influence_reaction_a](#influence_reaction_a),
`R_B = 1 - (span - load_x) / span = load_x / span`.

### Steps in the code

1. Check `span` and `load_x` as above.
2. One division `load_x / span`. No branch.

Range and errors: as for `influence_reaction_a`.

## influence_shear

Calculates the shear at `section` for a unit force at `load_x`. The shear is the sum of the vertical
forces left of the section, so a force that stands at the section counts: the value is the one on the
right side of that force (S4).

Equation: `V = R_A - [load_x <= section]` where `[ ]` is 1 when true and 0 otherwise.

### Derivation

Cut the span at `section` and sum the vertical forces of the left part. Support A gives `R_A` up. The unit
force is on the left part when `load_x <= section` and then gives `-1`. So for `load_x <= section`,
`V = (span - load_x) / span - 1 = -load_x / span`; for `load_x > section`, `V = (span - load_x) / span`.

### Steps in the code

1. Check `span`, `section` and `load_x`.
2. One branch on `load_x <= section`: `-(load_x / span)` or `(span - load_x) / span`.

Range and errors: `InvalidInput` for `"span"`, `"section"`, `"load_x"`; `NoValue` when not finite.

## influence_moment

Calculates the bending moment at `section` for a unit force at `load_x` (length units; a positive moment sags).

Equation: `M = load_x * (span - section) / span` for `load_x <= section`, else `section * (span - load_x) / span`.

### Derivation

Take moments about the section of the forces left of it, sagging positive: `M = R_A * section - (section - load_x) * [load_x < section]`.
For `load_x <= section`: `M = section * (span - load_x) / span - section + load_x = load_x * (span - section) / span`
(at `load_x = section` both terms agree). For `load_x > section`: `M = R_A * section = section * (span - load_x) / span`.

### Steps in the code

1. Check `span`, `section`, `load_x`.
2. One branch on `load_x <= section`, then one product and one quotient.

Range and errors: as for `influence_shear`.

## influence_deflection

Calculates the deflection at `section` for a unit force at `load_x`, for constant `E` and `I` (downward positive in the code's sign rule).

What the code does: it forms `alpha, beta` (the load position ratios `a/l` and `(l-a)/l`, swapped when `section < load_x`),
`xi` (distance from the nearer support, over the span) and `distance = |section - load_x| / span`. The shape is
`-alpha * xi * (distance * (beta + xi) + 2 * alpha * beta) / 6`, and the result is `(span/E) * (span/I) * span * shape`.
There is one branch (`section < load_x`) and no series or iteration.

Range and errors: `InvalidInput` for `"span"`, `"section"`, `"load_x"`, `"e"`, `"i"`; `NoValue` when not finite.

Source: the closed form was derived for this crate and checked by route S; no source was read, and this
method section has no full derivation yet.

## influence_slope

Calculates the slope at `section` for a unit force at `load_x`, for constant `E` and `I`.

What the code does: the same ratios as `influence_deflection`. The shape is
`alpha * (beta * (1 + alpha) - 3 * xi^2) / 6`; the sign is `-1` when `section < load_x`, else `+1`; the result is
`(span/E) * (span/I) * sign * shape`. One branch for the ratios and one for the sign; no series or iteration.

Range and errors: as for `influence_deflection`.

Source: derived for this crate and checked by route S; no source was read, and there is no full derivation yet.
