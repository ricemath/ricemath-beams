# C API of ricemath-beams

The C library `capi/` is a thin layer over the Rust crate. It has no formula of its own: each function calls
the Rust function of the same item, and each result has the bits of the Rust result. The header is
`capi/include/ricemath_beams.h` (C99, valid C++11). The library is not published.

## Build and link

```sh
cargo build --release -p ricemath-beams-capi
```

This makes `target/release/libricemath_beams_capi.a` (static) and the shared library in the same folder.
On Linux, link the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_beams_capi.a -ldl -lpthread -lm
```

Link the shared library, and set `LD_LIBRARY_PATH` to run the program:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_beams_capi -lm
LD_LIBRARY_PATH=target/release ./a.out
```

## Names

A function of f64 is named `rm_beams_<function>`. The same function in f32 has the ending `_f32`
(`rm_beams_at_f32`). Every evaluation function returns a code (`int32_t`), takes the inputs, and has the
output pointer `out` followed by the optional error pointer `detail` as its last argument.

## Beam kinds

`rm_beams_beam` holds `kind` and `args[4]`. `args` are the arguments of `new` of the Rust type, in order;
unused items are ignored. `rm_beams_extremes` finds the extreme values in closed form or by the search of
the crate, as the last column says.

| Kind | Code | Rust type | Arguments of `new` | Extreme values |
|---|---|---|---|---|
| `RM_BEAMS_SIMPLE_POINT` | 0 | `SimplePoint` | span, a, p | closed form |
| `RM_BEAMS_SIMPLE_UNIFORM` | 1 | `SimpleUniform` | span, w | closed form |
| `RM_BEAMS_SIMPLE_PARTIAL_UNIFORM` | 2 | `SimplePartialUniform` | span, a1, a2, w | search |
| `RM_BEAMS_SIMPLE_TRIANGULAR` | 3 | `SimpleTriangular` | span, w | closed form |
| `RM_BEAMS_SIMPLE_COUPLE` | 4 | `SimpleCouple` | span, a, m | search (couple at a) |
| `RM_BEAMS_SIMPLE_END_MOMENTS` | 5 | `SimpleEndMoments` | span, ma, mb | search |
| `RM_BEAMS_CANTILEVER_POINT` | 6 | `CantileverPoint` | length, a, p | closed form |
| `RM_BEAMS_CANTILEVER_UNIFORM` | 7 | `CantileverUniform` | length, w | closed form |
| `RM_BEAMS_CANTILEVER_END_COUPLE` | 8 | `CantileverEndCouple` | length, m | closed form |
| `RM_BEAMS_CANTILEVER_PARTIAL_UNIFORM` | 9 | `CantileverPartialUniform` | length, a1, a2, w | closed form |
| `RM_BEAMS_CANTILEVER_TRIANGULAR` | 10 | `CantileverTriangular` | length, w | closed form |
| `RM_BEAMS_FIXED_POINT` | 11 | `FixedPoint` | span, a, p | closed form |
| `RM_BEAMS_FIXED_UNIFORM` | 12 | `FixedUniform` | span, w | closed form |
| `RM_BEAMS_PROPPED_POINT` | 13 | `ProppedPoint` | span, a, p | search |
| `RM_BEAMS_PROPPED_UNIFORM` | 14 | `ProppedUniform` | span, w | closed form |
| `RM_BEAMS_OVERHANG_POINT` | 15 | `OverhangPoint` | span, overhang, p | closed form |
| `RM_BEAMS_OVERHANG_UNIFORM` | 16 | `OverhangUniform` | span, overhang, w | search |

`rm_beams_kind_name(kind)` gives the name of a kind as a static string (null for an unknown kind).

## Load kinds and supports

Load kinds of `rm_beams_load` (`kind`, `args[4]`): `RM_BEAMS_LOAD_POINT` 0 `{a, p}`;
`RM_BEAMS_LOAD_COUPLE` 1 `{a, m}`; `RM_BEAMS_LOAD_DISTRIBUTED` 2 `{a1, a2, w1, w2}`.

Support codes of `rm_beams_loaded_beam`: `RM_BEAMS_SIMPLE_SIMPLE` 0, `RM_BEAMS_FIXED_FREE` 1,
`RM_BEAMS_FIXED_FIXED` 2, `RM_BEAMS_FIXED_SIMPLE` 3.

## Other exports

| Function (and `_f32`) | Arguments before `out` | `out` |
|---|---|---|
| `rm_beams_reactions` | beam | `rm_beams_reactions_t` |
| `rm_beams_at` | beam, x, e, i | `rm_beams_response` |
| `rm_beams_extremes` | beam, e, i | `rm_beams_extremes_t` |
| `rm_beams_search_extremes` | beam, e, i, couples, count | `rm_beams_extremes_t` |
| `rm_beams_loaded_reactions` | loaded beam | `rm_beams_reactions_t` |
| `rm_beams_loaded_at` | loaded beam, x, e, i | `rm_beams_response` |
| `rm_beams_loaded_extremes` | loaded beam, e, i | `rm_beams_extremes_t` |
| `rm_beams_influence_reaction_a` | span, load_x | one value |
| `rm_beams_influence_reaction_b` | span, load_x | one value |
| `rm_beams_influence_shear` | span, section, load_x | one value |
| `rm_beams_influence_moment` | span, section, load_x | one value |
| `rm_beams_moving_max_moment_at` | span, section, axles, axle_count, spacings, spacing_count | `rm_beams_moving_moment` |
| `rm_beams_moving_max_moment` | span, axles, axle_count, spacings, spacing_count | `rm_beams_moving_moment` |
| `rm_beams_continuous_span_ends` | spans, n | n items of `rm_beams_span_ends` |
| `rm_beams_continuous_at` | spans, n, span, x, e, i | `rm_beams_response` |
| `rm_beams_influence_deflection`, `rm_beams_influence_slope` | span, section, load_x, e, i | one value |
| `rm_beams_continuous_extremes` | spans, n, e, i | n items of `rm_beams_extremes_t` |

`rm_beams_status_name(status)` and `rm_beams_version()` return static strings. Do not free them.

## Error codes

| Kind | Constant | Meaning |
|---|---|---|
| 0 | `RM_BEAMS_OK` | The call worked and wrote `*out`. |
| 1 | `RM_BEAMS_INVALID_INPUT` | An input is not valid. |
| 2 | `RM_BEAMS_LENGTH_MISMATCH` | Two input arrays do not match in length. |
| 3 | `RM_BEAMS_NO_VALUE` | The item has no value for the input. |
| 4 | `RM_BEAMS_NULL_POINTER` | A pointer is null where it must not be. |
| 5 | `RM_BEAMS_PANIC` | A Rust panic was caught at the boundary. |
| 6 | `RM_BEAMS_UNKNOWN_ERROR` | An error that the C library does not name. |

Success is code 0. An error is `kind + 256 * (position + 1)`, where `position` is the zero-based
argument position among **all** C arguments, including output pointers. With no applicable argument,
the position part is zero and the code is the kind alone; panic is 5 and an unknown core error is 6.

Decode with `rm_beams_error_kind(code)` (`code & 255`) and `rm_beams_error_kind_name(code)`.
For an error, `(code >> 8) - 1` gives its argument position, or -1 when no argument applies.
`rm_beams_status_name` continues to take a kind. Both name functions return `unknown` for an unknown kind.

The same argument positions apply to `_f32`. Each list below includes `out` and starts at position 0; `detail` follows `out`:

| Functions (prefix `rm_beams_`) | Arguments in position order |
|---|---|
| `reactions`, `loaded_reactions` | beam, out |
| `at`, `loaded_at` | beam, x, e, i, out |
| `extremes`, `loaded_extremes` | beam, e, i, out |
| `search_extremes` | beam, e, i, couples, count, out |
| `influence_reaction_a`, `influence_reaction_b` | span, load_x, out |
| `influence_shear`, `influence_moment` | span, section, load_x, out |
| `moving_max_moment_at` | span, section, axles, axle_count, spacings, spacing_count, out |
| `moving_max_moment` | span, axles, axle_count, spacings, spacing_count, out |
| `continuous_span_ends` | spans, n, out |
| `continuous_at` | spans, n, span, x, e, i, out |
| `influence_deflection`, `influence_slope` | span, section, load_x, e, i, out |
| `continuous_extremes` | spans, n, e, i, out |

The core or boundary error name selects the argument. In functions with `beam`, an unmatched name
refers to a part of `*beam` and gives position 0: `kind`, `args`, `span`, `w`, `p`, `a`, `a1`, `a2`,
`m`, `ma`, `mb`, `overhang`, `length`, `supports`, `loads`, and `couples` when no `couples` argument exists.
This includes a null `beam->loads`. In other functions an unmatched name has no argument position.
The code does not carry which field of `*beam`, a `loads` item or a `spans` item is wrong, the
`expected` and `found` counts, or the reason text. The detail struct carries the core field name,
the counts when applicable, and the reason; it does not identify an array element.

## Error details

All 36 computing functions take `rm_beams_error_detail *detail` after `out`, shared by f64 and f32.
A null `detail` is allowed and never changes the return code. A nonnull struct is written for every
outcome and is all zero on success. Its size is 208 bytes:

| Type | Field | Offset (bytes) |
|---|---|---|
| `int32_t` | `code` | 0 |
| `uint32_t` | `set` | 4 |
| `uint64_t` | `expected` | 8 |
| `uint64_t` | `found` | 16 |
| `uint64_t` | `index` | 24 |
| `double` | `expected_value` | 32 |
| `double` | `found_value` | 40 |
| `char[32]` | `field` | 48 |
| `char[128]` | `reason` | 80 |

`code` equals the returned code. `set` selects valid numeric fields: `RM_BEAMS_DETAIL_EXPECTED` (1),
`RM_BEAMS_DETAIL_FOUND` (2), `RM_BEAMS_DETAIL_INDEX` (4), `RM_BEAMS_DETAIL_EXPECTED_VALUE` (8), and
`RM_BEAMS_DETAIL_FOUND_VALUE` (16). `LengthMismatch` sets only `expected` and `found` (`set` is 3),
including a valid count of zero. No other error has a number; unused numeric fields are zero.

The code identifies the C argument, for example `beam`; `field` preserves the core name, for example
`span`, `kind`, `loads` or `supports`. `field` and `reason` are zero-terminated UTF-8, cut at complete
characters to at most 31 and 127 bytes. Null pointers use `the pointer is null`; panic uses an empty
field and `the library had an internal error`. A length mismatch has an empty reason.

Use one aligned, writable struct per call in progress. It must not overlap any other argument,
including input arrays or `out`; overlap is not checked. Computation finishes before `out` is written
(on success only), then detail is written. The library stores no error state. The caller may retain,
copy or pass detail to another thread after the call returns.

## Rules

- **Output rule.** With status 0 the function writes `*out` (`rm_beams_continuous_span_ends` and `rm_beams_continuous_extremes` write n
  items, n at most 16). With another status it does not write `out`. Detail is written in either case.
  An output must not overlap an input.
- **Null rule.** A null array with count 0 is empty. Any other null pointer except `detail` gives kind 4 with its
  argument position. The order of null checks is unchanged: `beam`, then `out`, then input arrays;
  functions without `beam` check `out` before input arrays.
- **Panic rule.** A panic does not cross the C boundary. The call catches it and returns code 5.
- **Thread rule.** The C library has no state. A returned code can be passed to and decoded on any thread,
  even after other calls or after the original thread exits.
- **Span limit.** `rm_beams_continuous_span_ends`, `rm_beams_continuous_extremes` and `rm_beams_continuous_at` take at most 16 spans. More
  gives kind 1 at position 0 (`spans`).
- **No units.** The crate has no units. Use one consistent set of units for every input.
- **`no_std`.** A `no_std` build of the C library is not made yet.

## Sign rules

The rules S1 to S7 of `PLAN.md` hold for every function:

- S1: x is measured from the left end of the beam, 0 <= x <= length.
- S2: a positive point force p and distributed load w act downward; a positive couple m is clockwise.
- S3: a support force (force_a, force_b) is positive upward.
- S4: shear V sums the upward forces left of the section (dM/dx = V); `PLAN.md` gives the ends.
- S5: a positive bending moment M is sagging; moment_a and moment_b are the moments at fixed supports.
- S6: a positive deflection is upward, and E I * deflection'' = M.
- S7: the slope is the derivative of the deflection (radians, positive counterclockwise).

## Example

The program is `capi/examples/example.c`. The gate builds it with the static and the shared library, runs
both, and compares each output with the block below.

<!-- expected output of capi/examples/example.c -->
```text
reactions 30 30
extremes 45 3 -0.0100446428571429 3
at -3.33333333333333 10 0.000165343915343915 -0.00228174603174603
at_f32 -3.33333 10 0.000165344 -0.00228175
loaded reactions 19.4074074074074 14.5925925925926 -20.8888888888889 -16.4444444444444
loaded extremes -20.8888888888889 0 -0.00130832882560196 2.82528716463913
moving 80 5 19
span 0 ends 0 -6 4.5 -7.5
span 1 ends -6 0 7.5 -4.5
status 257 invalid_input
error code 257 kind invalid_input position 0
error detail span: must be finite and greater than 0
```
