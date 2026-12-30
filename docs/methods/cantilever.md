# Methods: cantilever constructors (src/cantilever.rs)

## CantileverPoint::new

### Definition

Builds the description of a cantilever of `length` fixed at `x = 0` with one point force `p` at distance `a`
from the fixed end. It checks `length > 0` and finite, `0 <= a <= length`, and `p` finite, in this order, and
stores the three numbers. Errors: `InvalidInput` naming `"length"`, `"a"` or `"p"`. It calculates nothing else.

## CantileverUniform::new

### Definition

Builds the description of a cantilever of `length` fixed at `x = 0` with a uniform load `w` on the full
length. It checks `length > 0` and finite, then `w` finite, and stores them. Errors: `InvalidInput` naming
`"length"` or `"w"`. It calculates nothing else.
