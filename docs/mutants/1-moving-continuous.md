Previously uncaught: 39; killed by this row: 16; equivalent: 22; blocked by a production defect: 1.

The locations below use the production source line and column numbers from the
original mutation report; production code is unchanged.

The reaction tests exercise the private span adapter directly because the extreme
search currently uses its responses without requesting its reactions. Exact force
balance supplies the expected reactions. The support moments are zero by the
component APIs; the negative end-moment gradient test also checks their zero bits.
Operator mutations below are token replacements, with Rust precedence preserved.
Moving tests use a single loaded axle, possibly with unloaded axles,
whose unique peak is at midspan, and check all three result fields.
Additional cases check equal-peak ties in both precisions and attainment by the
whole train for mixed axle weights and boundary spacings.

The moving search enumerates every consecutive axle group. Relaxing an outside-axle
bound preserves the interior peak candidates: an omitted axle has nonnegative load,
and an included axle outside the span contributes a nonpositive influence ordinate
at an in-span section. If the section is outside the span, the one-sided groups
created by these bounds have nonpositive moment. A collapsed interval puts an
outer axle on a support with zero moment contribution, also represented by the
adjacent group. These facts explain why several bound mutations survive.

The targeted 39-mutant run caught all eight force-sum changes in
`span_reactions_add_all_three_load_parts`, all six tie changes in
`ties_keep_the_earlier_front_and_identical_front_keeps_the_section`, and the
`moving.rs:163:34` multiplication change with the moving boundary cases.
The overflow regression catches `moving.rs:175:19` (`>` to `>=`): skipping
collapsed infinite bounds changes `NoValue` into success. No production code changed.

Verification used cargo-mutants 27.1.0. The final targeted run included the packet's
39 mutations and three additional tie variants: 19 caught, 23 missed, no timeouts.
The packet counts are therefore 16 caught, 22 equivalent and one blocked case below.
The complete 310-mutant module sweep did not finish within the execution budget.

## Production defect blocking a correct reference test

| Location | Mutation | Reason |
|---|---|---|
| `moving.rs:175:19` | `>` to `==` | Inverted intervals can evaluate `0 * infinity` before a valid group; distinguishing this from the genuine zero result for huge finite offsets would freeze an incorrect single-force peak. |

At `moving.rs:189`, summing the span, axle offset and centroid before dividing by
two can overflow even when the final front is finite. A native probe with f32 span
`2^127`, axles `[0, 1]` and spacing `3 * 2^125` returned moment `3 * 2^123` at
section `2^125`; exact single-force statics gives moment `2^125`, section `2^126`
and front `5 * 2^125`. This production defect is left unchanged as required.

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
| `moving.rs:162:18` | `>` to `<` | Since `i` is unsigned, this removes only the preceding-axle bound and preserves all interior peak candidates in the exhaustive group search. |
| `moving.rs:163:34` | `+` to `-` | Nonnegative preceding offsets make the lower bound smaller, admitting only the redundant group candidates described above. |
| `moving.rs:164:26` | `>` to `<` | Selecting the smaller lower bound relaxes the group interval without removing any interior peak candidate. |
| `moving.rs:164:26` | `>` to `==` | Assigning an equal bound changes nothing, so this removes only the redundant preceding-axle constraint. |
| `moving.rs:169:18` | `<` to `>` | The last axle index cannot exceed itself, so this removes only the following-axle bound while preserving interior peaks. |
| `moving.rs:171:26` | `<` to `==` | Assigning an equal bound changes nothing, so this removes only the redundant following-axle constraint. |
| `moving.rs:171:26` | `<` to `>` | Selecting the larger upper bound relaxes the group interval without removing any interior peak candidate. |
| `moving.rs:190:34` | `<` to `==` | Removing the lower clamp preserves interior stationary peaks and admits only redundant candidates missing preceding axles or including off-span trailing axles. |
| `moving.rs:192:33` | `>` to `==` | Removing the upper clamp preserves interior stationary peaks and admits only redundant candidates missing following axles or including off-span leading axles. |
