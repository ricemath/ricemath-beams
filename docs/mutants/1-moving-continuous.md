Previously uncaught: 39; killed by this row: pending verification; equivalent: pending verification.

The locations below use the production source line and column numbers from the
original mutation report; production code is unchanged.

The reaction tests exercise the private span adapter directly because the extreme
search currently uses its responses without requesting its reactions. Exact force
balance supplies the expected reactions. The support moments are zero by the
component APIs; the negative end-moment gradient test also checks their zero bits.
Operator mutations below are token replacements, with Rust precedence preserved.
Moving tests use a single loaded axle, possibly with unloaded axles,
whose unique peak is at midspan, and check all three result fields.

## Equivalent mutations

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| `continuous.rs:223:34` | `+` to `*` | Both uniform and point support moments are positive zero, so their sum and product are positive zero. |
| `continuous.rs:223:34` | `+` to `-` | Both uniform and point support moments are positive zero, so their sum and difference are positive zero. |
| `continuous.rs:223:47` | `+` to `*` | Rust parses this as `u + p * m`, so adding the positive-zero uniform moment to the signed-zero product returns positive zero. |
| `continuous.rs:223:47` | `+` to `-` | The preceding sum is positive zero and the end-moment component is signed zero, so both addition and subtraction return positive zero. |
| `continuous.rs:224:34` | `+` to `*` | Both uniform and point support moments are positive zero, so their sum and product are positive zero. |
| `continuous.rs:224:34` | `+` to `-` | Both uniform and point support moments are positive zero, so their sum and difference are positive zero. |
| `continuous.rs:224:47` | `+` to `*` | Rust parses this as `u + p * m`, so adding the positive-zero uniform moment to the signed-zero product returns positive zero. |
| `continuous.rs:224:47` | `+` to `-` | The preceding sum is positive zero and the end-moment component is signed zero, so both addition and subtraction return positive zero. |
| `moving.rs:164:26` | `>` to `>=` | When bound equals lo, assigning bound back to lo preserves its nonnegative value and bits. |
| `moving.rs:171:26` | `<` to `<=` | When bound equals hi, assigning bound back to hi preserves its nonnegative value and bits. |
| `moving.rs:190:34` | `<` to `<=` | When front equals lo, clamping front to lo preserves its nonnegative value and bits. |
| `moving.rs:192:33` | `>` to `>=` | When front equals hi, clamping front to hi preserves its positive value and bits. |
| `continuous.rs:99:23` | `-` to `/` | The extra elimination iteration writes only the unused final diagonal and right-hand-side slots, while back substitution starts from index N-2. |
