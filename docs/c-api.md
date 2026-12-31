# C API of ricemath-beams, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-beams/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-beams/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-beams/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-beams/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-beams/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-beams/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-beams/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-beams/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-beams/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-beams/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-beams/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-beams/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-beams/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-beams/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-beams/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-beams/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-beams/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-beams/blob/main/cobol/README.md)

A beam is a long, stiff bar that carries weight, like a joist under a floor or a shelf on a wall. When a weight sits on a beam, the beam bends a little. This library tells you how much it bends and how hard the beam and its supports work. You give it the length of the beam, how it is held and what weight it carries. It gives back numbers that you can check against a limit. Engineers, builders, students and design programs use it. For example, give it a 4 metre beam on two supports with a weight of 10 kilonewtons in the middle (a kilonewton is a force of about 100 kilograms of weight). It answers that each support carries 5 kilonewtons.

The C library is a thin layer over the Rust crate. It has no formula of its own: each C function calls the Rust function of the same item, and each result has the bits of the Rust result. The header is `capi/include/ricemath_beams.h`. It is C99. It also works in C++ (C++11): it has `extern "C"` guards.

## Install

The C library is in this repository. It is in no package registry. Build it from a checkout:

```sh
cargo build --release -p ricemath-beams-capi
```

- Platforms: Linux with a C99 compiler and a Rust toolchain. The build makes `target/release/libricemath_beams_capi.a` (static) and the shared library in the same folder.
- Include line: `#include "ricemath_beams.h"` (give the compiler `-I capi/include`).

Link the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_beams_capi.a -ldl -lpthread -lm
```

The shared library names itself, not its build folder: on Linux its SONAME is `libricemath_beams_capi.so`, and on macOS its install name is `@rpath/libricemath_beams_capi.dylib`, so a program finds it through an rpath or a standard folder. Link the shared library, and set `LD_LIBRARY_PATH` to run the program when the library is in another folder:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_beams_capi -lm
LD_LIBRARY_PATH=target/release ./a.out
```

## Prebuilt archives

Download the C archives from [GitHub Releases](https://github.com/ricemath/ricemath-beams/releases).
Tags `v<version>` and `c-v<version>` build release archives.
A manual workflow run builds test artifacts only.

The archive name is `ricemath-beams-capi-<version>-<target>.tar.gz`.
Windows uses `ricemath-beams-capi-<version>-<target>.zip`.
Each archive has a folder named `ricemath-beams-capi-<version>-<target>`.
It contains `include/ricemath_beams.h`, the libraries in `lib/`, and `LICENSE-MIT`, `LICENSE-APACHE`, and `NOTICE`.

| Target | Shared library | Static or import library |
|---|---|---|
| `x86_64-unknown-linux-gnu` | `libricemath_beams_capi.so` | `libricemath_beams_capi.a` |
| `aarch64-unknown-linux-gnu` | `libricemath_beams_capi.so` | `libricemath_beams_capi.a` |
| `x86_64-apple-darwin` | `libricemath_beams_capi.dylib` | `libricemath_beams_capi.a` |
| `aarch64-apple-darwin` | `libricemath_beams_capi.dylib` | `libricemath_beams_capi.a` |
| `x86_64-pc-windows-msvc` | `ricemath_beams_capi.dll` | `ricemath_beams_capi.dll.lib` (import) and `ricemath_beams_capi.lib` (static, if built) |
| `aarch64-pc-windows-msvc` | `ricemath_beams_capi.dll` | `ricemath_beams_capi.dll.lib` (import) and `ricemath_beams_capi.lib` (static, if built) |

The Linux archives are built on Ubuntu 24.04.
Use a compatible system with glibc 2.39 or later.
The Windows archives use the MSVC ABI.
Keep the DLL on the program search path when you use its import library.

### Archives for a processor level

The normal archive is the baseline build. Use it unless you know the processor level.
The level archives are for x86-64 Linux and Windows only. Their names end with `-<level>`, for example
`ricemath-beams-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v3.tar.gz`.
Every level build turns off fused multiply-add. A replay of the stored results gives the same bits as the baseline build.

| Archive | Level | Use |
|---|---|---|
| Baseline (recommended): `ricemath-beams-capi-<version>-<target>` | Baseline of the target | Any processor of the target. Six targets. |
| `ricemath-beams-capi-<version>-<target>-x86-64-v3` | x86-64-v3 | Processors with AVX2, BMI2 and FMA. Linux and Windows x86-64. |
| `ricemath-beams-capi-<version>-<target>-x86-64-v4` | x86-64-v4 | Processors with AVX-512 (F, BW, CD, DQ, VL). Linux and Windows x86-64. |

To see the level of a Linux processor, run:

```sh
/lib64/ld-linux-x86-64.so.2 --help
```

The list at the end shows lines such as `x86-64-v3 (supported, searched)`.
A program stops on a processor below the level of its archive. Use the baseline archive when you are not sure.
If a release runner has no AVX-512, the x86-64-v4 archive is built and not run. The release text then says `built and not run`.

Download `SHA256SUMS.txt` and the archives from the same release into one folder.
Verify the files before you extract them:

```sh
sha256sum -c SHA256SUMS.txt
```

This command checks all ten archives.
If you download only one archive, select its line first:

```sh
grep -F 'ricemath-beams-capi-<version>-<target>.tar.gz' SHA256SUMS.txt | sha256sum -c -
```

Replace `<version>` and `<target>` with the archive values.
Use `.zip` for Windows.
Use the extracted `include/` and `lib/` paths in your compiler command.

## Quick start

The program below is `capi/examples/example.c`. It gets reactions, extreme values, values at a place, a beam with many loads, a moving train and a continuous beam. At the end it makes an error on purpose and reads the status code and the error detail. It is built with the static and the shared library, runs both, and compares each output with the block after it.

```c
/* Example of docs/c-api.md: the gate builds it and compares its output with the document. */
#include <stdio.h>
#include "ricemath_beams.h"

int main(void)
{
    const double e = 210e6;
    const double i = 8.0e-5;
    const rm_beams_beam uniform = {RM_BEAMS_SIMPLE_UNIFORM, {6.0, 10.0, 0.0, 0.0}};
    const rm_beams_beam point = {RM_BEAMS_SIMPLE_POINT, {6.0, 2.0, 10.0, 0.0}};
    const rm_beams_beam bad = {RM_BEAMS_SIMPLE_POINT, {0.0, 2.0, 10.0, 0.0}};
    const rm_beams_beam_f32 point32 = {RM_BEAMS_SIMPLE_POINT, {6.0f, 2.0f, 10.0f, 0.0f}};
    const rm_beams_load loads[2] = {{RM_BEAMS_LOAD_POINT, {2.0, 10.0, 0.0, 0.0}},
                                    {RM_BEAMS_LOAD_DISTRIBUTED, {0.0, 6.0, 4.0, 4.0}}};
    const rm_beams_loaded_beam loaded = {6.0, RM_BEAMS_FIXED_FIXED, loads, 2};
    const double axles[3] = {8.0, 32.0, 32.0};
    const double spacings[2] = {14.0, 14.0};
    const rm_beams_span_load spans[2] = {{4.0, 3.0, 0.0, 0.0}, {4.0, 3.0, 0.0, 0.0}};
    rm_beams_reactions_t r = {0.0, 0.0, 0.0, 0.0};
    rm_beams_extremes_t x = {0.0, 0.0, 0.0, 0.0};
    rm_beams_response s = {0.0, 0.0, 0.0, 0.0};
    rm_beams_response_f32 s32 = {0.0f, 0.0f, 0.0f, 0.0f};
    rm_beams_moving_moment mm = {0.0, 0.0, 0.0};
    rm_beams_span_ends ends[2];
    rm_beams_error_detail d;
    int32_t bad_status = 0;
    int32_t failed = 0;

    failed |= rm_beams_reactions(&uniform, &r, NULL);
    printf("reactions %.15g %.15g\n", r.force_a, r.force_b);
    failed |= rm_beams_extremes(&uniform, e, i, &x, NULL);
    printf("extremes %.15g %.15g %.15g %.15g\n", x.moment_value, x.moment_x, x.deflection_value, x.deflection_x);
    failed |= rm_beams_at(&point, 3.0, e, i, &s, NULL);
    printf("at %.15g %.15g %.15g %.15g\n", s.shear, s.moment, s.slope, s.deflection);
    failed |= rm_beams_at_f32(&point32, 3.0f, 210e6f, 8.0e-5f, &s32, NULL);
    printf("at_f32 %.6g %.6g %.6g %.6g\n", (double)s32.shear, (double)s32.moment, (double)s32.slope, (double)s32.deflection);
    failed |= rm_beams_loaded_reactions(&loaded, &r, NULL);
    printf("loaded reactions %.15g %.15g %.15g %.15g\n", r.force_a, r.force_b, r.moment_a, r.moment_b);
    failed |= rm_beams_loaded_extremes(&loaded, e, i, &x, NULL);
    printf("loaded extremes %.15g %.15g %.15g %.15g\n", x.moment_value, x.moment_x, x.deflection_value, x.deflection_x);
    failed |= rm_beams_moving_max_moment(10.0, axles, 3, spacings, 2, &mm, NULL);
    printf("moving %.15g %.15g %.15g\n", mm.value, mm.section, mm.front);
    failed |= rm_beams_continuous_span_ends(spans, 2, ends, NULL);
    printf("span 0 ends %.15g %.15g %.15g %.15g\n", ends[0].moment_left, ends[0].moment_right, ends[0].shear_left, ends[0].shear_right);
    printf("span 1 ends %.15g %.15g %.15g %.15g\n", ends[1].moment_left, ends[1].moment_right, ends[1].shear_left, ends[1].shear_right);
    bad_status = rm_beams_reactions(&bad, &r, &d);
    printf("status %d %s\n", (int)bad_status, rm_beams_status_name(rm_beams_error_kind(bad_status)));
    printf("error code %d kind %s position %d\n", (int)bad_status,
           rm_beams_error_kind_name(bad_status), (int)((bad_status >> 8) - 1));
    printf("error detail %s: %s\n", d.field, d.reason);
    return failed != 0;
}
```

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

The examples in the function sections are short. Each one is the body of `main` in a program that starts with `#include <stdio.h>` and `#include "ricemath_beams.h"`. The block after an example is its real output. A test compiles and runs each example and compares the output.

## Functions

Every function takes the output pointer `out`, then the optional error pointer `detail`. It returns a code of type `int32_t`: 0 is success. A function for single precision has the ending `_f32` (`rm_beams_at_f32`) and uses `float`. The sections show the `double` form. The functions are:

- [`simple_point`](#simple_point)
- [`simple_uniform`](#simple_uniform)
- [`simple_partial_uniform`](#simple_partial_uniform)
- [`simple_triangular`](#simple_triangular)
- [`simple_couple`](#simple_couple)
- [`simple_end_moments`](#simple_end_moments)
- [`cantilever_point`](#cantilever_point)
- [`cantilever_uniform`](#cantilever_uniform)
- [`cantilever_end_couple`](#cantilever_end_couple)
- [`cantilever_partial_uniform`](#cantilever_partial_uniform)
- [`cantilever_triangular`](#cantilever_triangular)
- [`fixed_point`](#fixed_point)
- [`fixed_uniform`](#fixed_uniform)
- [`propped_point`](#propped_point)
- [`propped_uniform`](#propped_uniform)
- [`overhang_point`](#overhang_point)
- [`overhang_uniform`](#overhang_uniform)
- [`loaded_beam`](#loaded_beam)
- [`influence_reaction_a`](#influence_reaction_a)
- [`influence_reaction_b`](#influence_reaction_b)
- [`influence_shear`](#influence_shear)
- [`influence_moment`](#influence_moment)
- [`influence_deflection`](#influence_deflection)
- [`influence_slope`](#influence_slope)
- [`moving_max_moment_at`](#moving_max_moment_at)
- [`moving_max_moment`](#moving_max_moment)
- [`continuous_span_ends`](#continuous_span_ends)
- [`continuous_at`](#continuous_at)
- [`continuous_extremes`](#continuous_extremes)
- [`search_extremes`](#search_extremes)
- [`beam_check`](#beam_check)
- [`reactions`](#reactions)
- [`at`](#at)
- [`extremes`](#extremes)

Not in this language: ExactNumber, Fraction, length

`rm_beams_beam` holds `kind` and `args[4]`. `args` are the arguments of the beam type, in order; unused items are ignored. You make a beam by filling the struct. Each beam kind has its own section below. `rm_beams_kind_name(kind)` gives the name of a kind as a static string (null for an unknown kind).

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

`rm_beams_status_name(status)`, `rm_beams_error_kind_name(code)`, `rm_beams_kind_name(kind)` and `rm_beams_version()` return static strings. Do not free them.

### `simple_point` (`RM_BEAMS_SIMPLE_POINT`)

- **In plain words:** Answers: what happens in a beam that rests on two supports, with one heavy weight on it? Use it for a plank on two blocks with one load.

- **Call:**

```c
rm_beams_beam b = {RM_BEAMS_SIMPLE_POINT, {span, a, p}};  /* then pass &b to a function */
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam.kind` | `uint32_t` | none | The kind of beam. Use `RM_BEAMS_SIMPLE_POINT`. | A kind from the table of kinds. |
| `beam.args[0]` | `double` | length | Length of the beam between its supports. | Above 0, finite. |
| `beam.args[1]` | `double` | length | Where the force or couple acts, from the left end (from the wall for a cantilever). | From 0 up to the span or length. |
| `beam.args[2]` | `double` | force | The force. Positive means down. | Any finite number. |
| `beam.args[3]` | `double` | none | Not used. | Ignored. |

- **Result:** Nothing is computed yet. The beam is the struct `rm_beams_beam`. Pass it to `rm_beams_reactions`, `rm_beams_at`, `rm_beams_extremes` or `rm_beams_search_extremes`. The example prints the status and the four reaction values.

- **Errors:** The first function that gets the beam checks the inputs. It returns code 1 (`RM_BEAMS_INVALID_INPUT`) when an input is not a finite number or breaks a limit above, or when `kind` is unknown. The position in the code is 0 (the `beam` argument), and `detail.field` names the input (for example `span`). Correct that input.

- **Example:**

```c
const rm_beams_beam b = {RM_BEAMS_SIMPLE_POINT, {6, 2, 10, 0}};
rm_beams_reactions_t r;
int32_t s = rm_beams_reactions(&b, &r, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", (int)s, r.force_a, r.force_b, r.moment_a, r.moment_b);
```

```text
0 6.66666666666667 3.33333333333333 0 0
```

- **Method:** Uses the standard textbook equations for a simply supported beam with one point force.

### `simple_uniform` (`RM_BEAMS_SIMPLE_UNIFORM`)

- **In plain words:** Answers: what happens in a beam on two supports when a load is spread evenly along its whole length? Use it for a floor joist that carries a floor.

- **Call:**

```c
rm_beams_beam b = {RM_BEAMS_SIMPLE_UNIFORM, {span, w}};  /* then pass &b to a function */
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam.kind` | `uint32_t` | none | The kind of beam. Use `RM_BEAMS_SIMPLE_UNIFORM`. | A kind from the table of kinds. |
| `beam.args[0]` | `double` | length | Length of the beam between its supports. | Above 0, finite. |
| `beam.args[1]` | `double` | force per length | The load for each unit of length (for a triangular load, its largest value). Positive means down. | Any finite number. |
| `beam.args[2]` | `double` | none | Not used. | Ignored. |
| `beam.args[3]` | `double` | none | Not used. | Ignored. |

- **Result:** Nothing is computed yet. The beam is the struct `rm_beams_beam`. Pass it to `rm_beams_reactions`, `rm_beams_at`, `rm_beams_extremes` or `rm_beams_search_extremes`. The example prints the status and the four reaction values.

- **Errors:** The first function that gets the beam checks the inputs. It returns code 1 (`RM_BEAMS_INVALID_INPUT`) when an input is not a finite number or breaks a limit above, or when `kind` is unknown. The position in the code is 0 (the `beam` argument), and `detail.field` names the input (for example `span`). Correct that input.

- **Example:**

```c
const rm_beams_beam b = {RM_BEAMS_SIMPLE_UNIFORM, {6, 10, 0, 0}};
rm_beams_reactions_t r;
int32_t s = rm_beams_reactions(&b, &r, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", (int)s, r.force_a, r.force_b, r.moment_a, r.moment_b);
```

```text
0 30 30 0 0
```

- **Method:** Uses the standard textbook equations for a simply supported beam with an even load.

### `simple_partial_uniform` (`RM_BEAMS_SIMPLE_PARTIAL_UNIFORM`)

- **In plain words:** Answers: what happens in a beam on two supports when an even load covers only a part of it? Use it for a pile of bricks that lies on a part of a plank.

- **Call:**

```c
rm_beams_beam b = {RM_BEAMS_SIMPLE_PARTIAL_UNIFORM, {span, a1, a2, w}};  /* then pass &b to a function */
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam.kind` | `uint32_t` | none | The kind of beam. Use `RM_BEAMS_SIMPLE_PARTIAL_UNIFORM`. | A kind from the table of kinds. |
| `beam.args[0]` | `double` | length | Length of the beam between its supports. | Above 0, finite. |
| `beam.args[1]` | `double` | length | Where the load starts, from the left end (from the wall for a cantilever). | From 0 up to the span or length. |
| `beam.args[2]` | `double` | length | Where the load ends. | Above `a1`, up to the span or length. |
| `beam.args[3]` | `double` | force per length | The load for each unit of length (for a triangular load, its largest value). Positive means down. | Any finite number. |

- **Result:** Nothing is computed yet. The beam is the struct `rm_beams_beam`. Pass it to `rm_beams_reactions`, `rm_beams_at`, `rm_beams_extremes` or `rm_beams_search_extremes`. The example prints the status and the four reaction values.

- **Errors:** The first function that gets the beam checks the inputs. It returns code 1 (`RM_BEAMS_INVALID_INPUT`) when an input is not a finite number or breaks a limit above, or when `kind` is unknown. The position in the code is 0 (the `beam` argument), and `detail.field` names the input (for example `span`). Correct that input.

- **Example:**

```c
const rm_beams_beam b = {RM_BEAMS_SIMPLE_PARTIAL_UNIFORM, {6, 1, 4, 10}};
rm_beams_reactions_t r;
int32_t s = rm_beams_reactions(&b, &r, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", (int)s, r.force_a, r.force_b, r.moment_a, r.moment_b);
```

```text
0 17.5 12.5 0 0
```

- **Method:** Uses the standard textbook equations for a simply supported beam with an even load on a part of the span.

### `simple_triangular` (`RM_BEAMS_SIMPLE_TRIANGULAR`)

- **In plain words:** Answers: what happens in a beam on two supports when the load grows in a straight line from zero at the left support to a peak at the right support? Use it for water that pushes on a sloping beam.

- **Call:**

```c
rm_beams_beam b = {RM_BEAMS_SIMPLE_TRIANGULAR, {span, w}};  /* then pass &b to a function */
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam.kind` | `uint32_t` | none | The kind of beam. Use `RM_BEAMS_SIMPLE_TRIANGULAR`. | A kind from the table of kinds. |
| `beam.args[0]` | `double` | length | Length of the beam between its supports. | Above 0, finite. |
| `beam.args[1]` | `double` | force per length | The load for each unit of length (for a triangular load, its largest value). Positive means down. | Any finite number. |
| `beam.args[2]` | `double` | none | Not used. | Ignored. |
| `beam.args[3]` | `double` | none | Not used. | Ignored. |

- **Result:** Nothing is computed yet. The beam is the struct `rm_beams_beam`. Pass it to `rm_beams_reactions`, `rm_beams_at`, `rm_beams_extremes` or `rm_beams_search_extremes`. The example prints the status and the four reaction values.

- **Errors:** The first function that gets the beam checks the inputs. It returns code 1 (`RM_BEAMS_INVALID_INPUT`) when an input is not a finite number or breaks a limit above, or when `kind` is unknown. The position in the code is 0 (the `beam` argument), and `detail.field` names the input (for example `span`). Correct that input.

- **Example:**

```c
const rm_beams_beam b = {RM_BEAMS_SIMPLE_TRIANGULAR, {6, 10, 0, 0}};
rm_beams_reactions_t r;
int32_t s = rm_beams_reactions(&b, &r, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", (int)s, r.force_a, r.force_b, r.moment_a, r.moment_b);
```

```text
0 10 20 0 0
```

- **Method:** Uses the standard textbook equations for a simply supported beam with a triangular load.

### `simple_couple` (`RM_BEAMS_SIMPLE_COUPLE`)

- **In plain words:** Answers: what happens in a beam on two supports when a pure twist (a couple) acts at one point? Use it for a bracket that twists the beam.

- **Call:**

```c
rm_beams_beam b = {RM_BEAMS_SIMPLE_COUPLE, {span, a, m}};  /* then pass &b to a function */
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam.kind` | `uint32_t` | none | The kind of beam. Use `RM_BEAMS_SIMPLE_COUPLE`. | A kind from the table of kinds. |
| `beam.args[0]` | `double` | length | Length of the beam between its supports. | Above 0, finite. |
| `beam.args[1]` | `double` | length | Where the force or couple acts, from the left end (from the wall for a cantilever). | From 0 up to the span or length. |
| `beam.args[2]` | `double` | force times length | The couple. Positive means clockwise. | Any finite number. |
| `beam.args[3]` | `double` | none | Not used. | Ignored. |

- **Result:** Nothing is computed yet. The beam is the struct `rm_beams_beam`. Pass it to `rm_beams_reactions`, `rm_beams_at`, `rm_beams_extremes` or `rm_beams_search_extremes`. The example prints the status and the four reaction values.

- **Errors:** The first function that gets the beam checks the inputs. It returns code 1 (`RM_BEAMS_INVALID_INPUT`) when an input is not a finite number or breaks a limit above, or when `kind` is unknown. The position in the code is 0 (the `beam` argument), and `detail.field` names the input (for example `span`). Correct that input.

- **Example:**

```c
const rm_beams_beam b = {RM_BEAMS_SIMPLE_COUPLE, {6, 2, 5, 0}};
rm_beams_reactions_t r;
int32_t s = rm_beams_reactions(&b, &r, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", (int)s, r.force_a, r.force_b, r.moment_a, r.moment_b);
```

```text
0 -0.833333333333333 0.833333333333333 0 0
```

- **Method:** Uses the standard textbook equations for a simply supported beam with one couple.

### `simple_end_moments` (`RM_BEAMS_SIMPLE_END_MOMENTS`)

- **In plain words:** Answers: what happens in a beam on two supports when the two ends are pushed by given bending moments and nothing else loads the beam? Use it when a joint at each end holds a known bending moment.

- **Call:**

```c
rm_beams_beam b = {RM_BEAMS_SIMPLE_END_MOMENTS, {span, ma, mb}};  /* then pass &b to a function */
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam.kind` | `uint32_t` | none | The kind of beam. Use `RM_BEAMS_SIMPLE_END_MOMENTS`. | A kind from the table of kinds. |
| `beam.args[0]` | `double` | length | Length of the beam between its supports. | Above 0, finite. |
| `beam.args[1]` | `double` | force times length | The couple at the left end. | Any finite number. |
| `beam.args[2]` | `double` | force times length | The couple at the right end. | Any finite number. |
| `beam.args[3]` | `double` | none | Not used. | Ignored. |

- **Result:** Nothing is computed yet. The beam is the struct `rm_beams_beam`. Pass it to `rm_beams_reactions`, `rm_beams_at`, `rm_beams_extremes` or `rm_beams_search_extremes`. The example prints the status and the four reaction values.

- **Errors:** The first function that gets the beam checks the inputs. It returns code 1 (`RM_BEAMS_INVALID_INPUT`) when an input is not a finite number or breaks a limit above, or when `kind` is unknown. The position in the code is 0 (the `beam` argument), and `detail.field` names the input (for example `span`). Correct that input.

- **Example:**

```c
const rm_beams_beam b = {RM_BEAMS_SIMPLE_END_MOMENTS, {6, 3, 2, 0}};
rm_beams_reactions_t r;
int32_t s = rm_beams_reactions(&b, &r, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", (int)s, r.force_a, r.force_b, r.moment_a, r.moment_b);
```

```text
0 -0.166666666666667 0.166666666666667 -0 -0
```

- **Method:** Uses the standard textbook equations for a simply supported beam with end moments.

### `cantilever_point` (`RM_BEAMS_CANTILEVER_POINT`)

- **In plain words:** Answers: what happens in a beam that is built into a wall at one end, with one weight on it? Use it for a shelf bracket with one load.

- **Call:**

```c
rm_beams_beam b = {RM_BEAMS_CANTILEVER_POINT, {length, a, p}};  /* then pass &b to a function */
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam.kind` | `uint32_t` | none | The kind of beam. Use `RM_BEAMS_CANTILEVER_POINT`. | A kind from the table of kinds. |
| `beam.args[0]` | `double` | length | Length of the beam (of a cantilever, from the wall). | Above 0, finite. |
| `beam.args[1]` | `double` | length | Where the force or couple acts, from the left end (from the wall for a cantilever). | From 0 up to the span or length. |
| `beam.args[2]` | `double` | force | The force. Positive means down. | Any finite number. |
| `beam.args[3]` | `double` | none | Not used. | Ignored. |

- **Result:** Nothing is computed yet. The beam is the struct `rm_beams_beam`. Pass it to `rm_beams_reactions`, `rm_beams_at`, `rm_beams_extremes` or `rm_beams_search_extremes`. The example prints the status and the four reaction values.

- **Errors:** The first function that gets the beam checks the inputs. It returns code 1 (`RM_BEAMS_INVALID_INPUT`) when an input is not a finite number or breaks a limit above, or when `kind` is unknown. The position in the code is 0 (the `beam` argument), and `detail.field` names the input (for example `span`). Correct that input.

- **Example:**

```c
const rm_beams_beam b = {RM_BEAMS_CANTILEVER_POINT, {4, 3, 10, 0}};
rm_beams_reactions_t r;
int32_t s = rm_beams_reactions(&b, &r, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", (int)s, r.force_a, r.force_b, r.moment_a, r.moment_b);
```

```text
0 10 0 -30 0
```

- **Method:** Uses the standard textbook equations for a cantilever with one point force.

### `cantilever_uniform` (`RM_BEAMS_CANTILEVER_UNIFORM`)

- **In plain words:** Answers: what happens in a beam built into a wall when an even load covers its whole length? Use it for a balcony slab that carries its own weight.

- **Call:**

```c
rm_beams_beam b = {RM_BEAMS_CANTILEVER_UNIFORM, {length, w}};  /* then pass &b to a function */
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam.kind` | `uint32_t` | none | The kind of beam. Use `RM_BEAMS_CANTILEVER_UNIFORM`. | A kind from the table of kinds. |
| `beam.args[0]` | `double` | length | Length of the beam (of a cantilever, from the wall). | Above 0, finite. |
| `beam.args[1]` | `double` | force per length | The load for each unit of length (for a triangular load, its largest value). Positive means down. | Any finite number. |
| `beam.args[2]` | `double` | none | Not used. | Ignored. |
| `beam.args[3]` | `double` | none | Not used. | Ignored. |

- **Result:** Nothing is computed yet. The beam is the struct `rm_beams_beam`. Pass it to `rm_beams_reactions`, `rm_beams_at`, `rm_beams_extremes` or `rm_beams_search_extremes`. The example prints the status and the four reaction values.

- **Errors:** The first function that gets the beam checks the inputs. It returns code 1 (`RM_BEAMS_INVALID_INPUT`) when an input is not a finite number or breaks a limit above, or when `kind` is unknown. The position in the code is 0 (the `beam` argument), and `detail.field` names the input (for example `span`). Correct that input.

- **Example:**

```c
const rm_beams_beam b = {RM_BEAMS_CANTILEVER_UNIFORM, {4, 10, 0, 0}};
rm_beams_reactions_t r;
int32_t s = rm_beams_reactions(&b, &r, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", (int)s, r.force_a, r.force_b, r.moment_a, r.moment_b);
```

```text
0 40 0 -80 0
```

- **Method:** Uses the standard textbook equations for a cantilever with an even load.

### `cantilever_end_couple` (`RM_BEAMS_CANTILEVER_END_COUPLE`)

- **In plain words:** Answers: what happens in a beam built into a wall when a twist (a couple) acts at the free end? Use it for a lever that you turn at its tip.

- **Call:**

```c
rm_beams_beam b = {RM_BEAMS_CANTILEVER_END_COUPLE, {length, m}};  /* then pass &b to a function */
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam.kind` | `uint32_t` | none | The kind of beam. Use `RM_BEAMS_CANTILEVER_END_COUPLE`. | A kind from the table of kinds. |
| `beam.args[0]` | `double` | length | Length of the beam (of a cantilever, from the wall). | Above 0, finite. |
| `beam.args[1]` | `double` | force times length | The couple. Positive means clockwise. | Any finite number. |
| `beam.args[2]` | `double` | none | Not used. | Ignored. |
| `beam.args[3]` | `double` | none | Not used. | Ignored. |

- **Result:** Nothing is computed yet. The beam is the struct `rm_beams_beam`. Pass it to `rm_beams_reactions`, `rm_beams_at`, `rm_beams_extremes` or `rm_beams_search_extremes`. The example prints the status and the four reaction values.

- **Errors:** The first function that gets the beam checks the inputs. It returns code 1 (`RM_BEAMS_INVALID_INPUT`) when an input is not a finite number or breaks a limit above, or when `kind` is unknown. The position in the code is 0 (the `beam` argument), and `detail.field` names the input (for example `span`). Correct that input.

- **Example:**

```c
const rm_beams_beam b = {RM_BEAMS_CANTILEVER_END_COUPLE, {4, 5, 0, 0}};
rm_beams_reactions_t r;
int32_t s = rm_beams_reactions(&b, &r, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", (int)s, r.force_a, r.force_b, r.moment_a, r.moment_b);
```

```text
0 0 0 -5 0
```

- **Method:** Uses the standard textbook equations for a cantilever with an end couple.

### `cantilever_partial_uniform` (`RM_BEAMS_CANTILEVER_PARTIAL_UNIFORM`)

- **In plain words:** Answers: what happens in a beam built into a wall when an even load covers only a part of it? Use it for a shelf with books on the middle part.

- **Call:**

```c
rm_beams_beam b = {RM_BEAMS_CANTILEVER_PARTIAL_UNIFORM, {length, a1, a2, w}};  /* then pass &b to a function */
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam.kind` | `uint32_t` | none | The kind of beam. Use `RM_BEAMS_CANTILEVER_PARTIAL_UNIFORM`. | A kind from the table of kinds. |
| `beam.args[0]` | `double` | length | Length of the beam (of a cantilever, from the wall). | Above 0, finite. |
| `beam.args[1]` | `double` | length | Where the load starts, from the left end (from the wall for a cantilever). | From 0 up to the span or length. |
| `beam.args[2]` | `double` | length | Where the load ends. | Above `a1`, up to the span or length. |
| `beam.args[3]` | `double` | force per length | The load for each unit of length (for a triangular load, its largest value). Positive means down. | Any finite number. |

- **Result:** Nothing is computed yet. The beam is the struct `rm_beams_beam`. Pass it to `rm_beams_reactions`, `rm_beams_at`, `rm_beams_extremes` or `rm_beams_search_extremes`. The example prints the status and the four reaction values.

- **Errors:** The first function that gets the beam checks the inputs. It returns code 1 (`RM_BEAMS_INVALID_INPUT`) when an input is not a finite number or breaks a limit above, or when `kind` is unknown. The position in the code is 0 (the `beam` argument), and `detail.field` names the input (for example `span`). Correct that input.

- **Example:**

```c
const rm_beams_beam b = {RM_BEAMS_CANTILEVER_PARTIAL_UNIFORM, {4, 1, 3, 10}};
rm_beams_reactions_t r;
int32_t s = rm_beams_reactions(&b, &r, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", (int)s, r.force_a, r.force_b, r.moment_a, r.moment_b);
```

```text
0 20 0 -40 0
```

- **Method:** Uses the standard textbook equations for a cantilever with an even load on a part of it.

### `cantilever_triangular` (`RM_BEAMS_CANTILEVER_TRIANGULAR`)

- **In plain words:** Answers: what happens in a beam built into a wall when the load is largest at the wall and falls in a straight line to zero at the free end? Use it for loose soil that leans on a short wall.

- **Call:**

```c
rm_beams_beam b = {RM_BEAMS_CANTILEVER_TRIANGULAR, {length, w}};  /* then pass &b to a function */
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam.kind` | `uint32_t` | none | The kind of beam. Use `RM_BEAMS_CANTILEVER_TRIANGULAR`. | A kind from the table of kinds. |
| `beam.args[0]` | `double` | length | Length of the beam (of a cantilever, from the wall). | Above 0, finite. |
| `beam.args[1]` | `double` | force per length | The load for each unit of length (for a triangular load, its largest value). Positive means down. | Any finite number. |
| `beam.args[2]` | `double` | none | Not used. | Ignored. |
| `beam.args[3]` | `double` | none | Not used. | Ignored. |

- **Result:** Nothing is computed yet. The beam is the struct `rm_beams_beam`. Pass it to `rm_beams_reactions`, `rm_beams_at`, `rm_beams_extremes` or `rm_beams_search_extremes`. The example prints the status and the four reaction values.

- **Errors:** The first function that gets the beam checks the inputs. It returns code 1 (`RM_BEAMS_INVALID_INPUT`) when an input is not a finite number or breaks a limit above, or when `kind` is unknown. The position in the code is 0 (the `beam` argument), and `detail.field` names the input (for example `span`). Correct that input.

- **Example:**

```c
const rm_beams_beam b = {RM_BEAMS_CANTILEVER_TRIANGULAR, {4, 10, 0, 0}};
rm_beams_reactions_t r;
int32_t s = rm_beams_reactions(&b, &r, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", (int)s, r.force_a, r.force_b, r.moment_a, r.moment_b);
```

```text
0 20 0 -26.6666666666667 0
```

- **Method:** Uses the standard textbook equations for a cantilever with a triangular load.

### `fixed_point` (`RM_BEAMS_FIXED_POINT`)

- **In plain words:** Answers: what happens in a beam that is held firmly at both ends, with one weight on it? Use it for a beam that is cast into two walls.

- **Call:**

```c
rm_beams_beam b = {RM_BEAMS_FIXED_POINT, {span, a, p}};  /* then pass &b to a function */
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam.kind` | `uint32_t` | none | The kind of beam. Use `RM_BEAMS_FIXED_POINT`. | A kind from the table of kinds. |
| `beam.args[0]` | `double` | length | Length of the beam between its supports. | Above 0, finite. |
| `beam.args[1]` | `double` | length | Where the force or couple acts, from the left end (from the wall for a cantilever). | From 0 up to the span or length. |
| `beam.args[2]` | `double` | force | The force. Positive means down. | Any finite number. |
| `beam.args[3]` | `double` | none | Not used. | Ignored. |

- **Result:** Nothing is computed yet. The beam is the struct `rm_beams_beam`. Pass it to `rm_beams_reactions`, `rm_beams_at`, `rm_beams_extremes` or `rm_beams_search_extremes`. The example prints the status and the four reaction values.

- **Errors:** The first function that gets the beam checks the inputs. It returns code 1 (`RM_BEAMS_INVALID_INPUT`) when an input is not a finite number or breaks a limit above, or when `kind` is unknown. The position in the code is 0 (the `beam` argument), and `detail.field` names the input (for example `span`). Correct that input.

- **Example:**

```c
const rm_beams_beam b = {RM_BEAMS_FIXED_POINT, {6, 2, 10, 0}};
rm_beams_reactions_t r;
int32_t s = rm_beams_reactions(&b, &r, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", (int)s, r.force_a, r.force_b, r.moment_a, r.moment_b);
```

```text
0 7.40740740740741 2.59259259259259 -8.88888888888889 -4.44444444444444
```

- **Method:** Uses the standard textbook equations for a beam fixed at both ends with one point force.

### `fixed_uniform` (`RM_BEAMS_FIXED_UNIFORM`)

- **In plain words:** Answers: what happens in a beam that is held firmly at both ends when an even load covers it? Use it for a slab that is cast into two walls.

- **Call:**

```c
rm_beams_beam b = {RM_BEAMS_FIXED_UNIFORM, {span, w}};  /* then pass &b to a function */
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam.kind` | `uint32_t` | none | The kind of beam. Use `RM_BEAMS_FIXED_UNIFORM`. | A kind from the table of kinds. |
| `beam.args[0]` | `double` | length | Length of the beam between its supports. | Above 0, finite. |
| `beam.args[1]` | `double` | force per length | The load for each unit of length (for a triangular load, its largest value). Positive means down. | Any finite number. |
| `beam.args[2]` | `double` | none | Not used. | Ignored. |
| `beam.args[3]` | `double` | none | Not used. | Ignored. |

- **Result:** Nothing is computed yet. The beam is the struct `rm_beams_beam`. Pass it to `rm_beams_reactions`, `rm_beams_at`, `rm_beams_extremes` or `rm_beams_search_extremes`. The example prints the status and the four reaction values.

- **Errors:** The first function that gets the beam checks the inputs. It returns code 1 (`RM_BEAMS_INVALID_INPUT`) when an input is not a finite number or breaks a limit above, or when `kind` is unknown. The position in the code is 0 (the `beam` argument), and `detail.field` names the input (for example `span`). Correct that input.

- **Example:**

```c
const rm_beams_beam b = {RM_BEAMS_FIXED_UNIFORM, {6, 10, 0, 0}};
rm_beams_reactions_t r;
int32_t s = rm_beams_reactions(&b, &r, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", (int)s, r.force_a, r.force_b, r.moment_a, r.moment_b);
```

```text
0 30 30 -30 -30
```

- **Method:** Uses the standard textbook equations for a beam fixed at both ends with an even load.

### `propped_point` (`RM_BEAMS_PROPPED_POINT`)

- **In plain words:** Answers: what happens in a beam that is built into a wall at the left and rests on a support at the right, with one weight on it? Use it for a beam with a post under its far end.

- **Call:**

```c
rm_beams_beam b = {RM_BEAMS_PROPPED_POINT, {span, a, p}};  /* then pass &b to a function */
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam.kind` | `uint32_t` | none | The kind of beam. Use `RM_BEAMS_PROPPED_POINT`. | A kind from the table of kinds. |
| `beam.args[0]` | `double` | length | Length of the beam between its supports. | Above 0, finite. |
| `beam.args[1]` | `double` | length | Where the force or couple acts, from the left end (from the wall for a cantilever). | From 0 up to the span or length. |
| `beam.args[2]` | `double` | force | The force. Positive means down. | Any finite number. |
| `beam.args[3]` | `double` | none | Not used. | Ignored. |

- **Result:** Nothing is computed yet. The beam is the struct `rm_beams_beam`. Pass it to `rm_beams_reactions`, `rm_beams_at`, `rm_beams_extremes` or `rm_beams_search_extremes`. The example prints the status and the four reaction values.

- **Errors:** The first function that gets the beam checks the inputs. It returns code 1 (`RM_BEAMS_INVALID_INPUT`) when an input is not a finite number or breaks a limit above, or when `kind` is unknown. The position in the code is 0 (the `beam` argument), and `detail.field` names the input (for example `span`). Correct that input.

- **Example:**

```c
const rm_beams_beam b = {RM_BEAMS_PROPPED_POINT, {6, 2, 10, 0}};
rm_beams_reactions_t r;
int32_t s = rm_beams_reactions(&b, &r, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", (int)s, r.force_a, r.force_b, r.moment_a, r.moment_b);
```

```text
0 8.51851851851852 1.48148148148148 -11.1111111111111 0
```

- **Method:** Uses the standard textbook equations for a propped cantilever with one point force.

### `propped_uniform` (`RM_BEAMS_PROPPED_UNIFORM`)

- **In plain words:** Answers: what happens in a beam that is built into a wall at the left and rests on a support at the right when an even load covers it? Use it for a floor beam with a post at one end.

- **Call:**

```c
rm_beams_beam b = {RM_BEAMS_PROPPED_UNIFORM, {span, w}};  /* then pass &b to a function */
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam.kind` | `uint32_t` | none | The kind of beam. Use `RM_BEAMS_PROPPED_UNIFORM`. | A kind from the table of kinds. |
| `beam.args[0]` | `double` | length | Length of the beam between its supports. | Above 0, finite. |
| `beam.args[1]` | `double` | force per length | The load for each unit of length (for a triangular load, its largest value). Positive means down. | Any finite number. |
| `beam.args[2]` | `double` | none | Not used. | Ignored. |
| `beam.args[3]` | `double` | none | Not used. | Ignored. |

- **Result:** Nothing is computed yet. The beam is the struct `rm_beams_beam`. Pass it to `rm_beams_reactions`, `rm_beams_at`, `rm_beams_extremes` or `rm_beams_search_extremes`. The example prints the status and the four reaction values.

- **Errors:** The first function that gets the beam checks the inputs. It returns code 1 (`RM_BEAMS_INVALID_INPUT`) when an input is not a finite number or breaks a limit above, or when `kind` is unknown. The position in the code is 0 (the `beam` argument), and `detail.field` names the input (for example `span`). Correct that input.

- **Example:**

```c
const rm_beams_beam b = {RM_BEAMS_PROPPED_UNIFORM, {6, 10, 0, 0}};
rm_beams_reactions_t r;
int32_t s = rm_beams_reactions(&b, &r, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", (int)s, r.force_a, r.force_b, r.moment_a, r.moment_b);
```

```text
0 37.5 22.5 -45 0
```

- **Method:** Uses the standard textbook equations for a propped cantilever with an even load.

### `overhang_point` (`RM_BEAMS_OVERHANG_POINT`)

- **In plain words:** Answers: what happens in a beam that rests on two supports and reaches past the right one, with one weight at the tip? Use it for a diving board with a person at the end.

- **Call:**

```c
rm_beams_beam b = {RM_BEAMS_OVERHANG_POINT, {span, overhang, p}};  /* then pass &b to a function */
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam.kind` | `uint32_t` | none | The kind of beam. Use `RM_BEAMS_OVERHANG_POINT`. | A kind from the table of kinds. |
| `beam.args[0]` | `double` | length | Length of the beam between its supports. | Above 0, finite. |
| `beam.args[1]` | `double` | length | Length of the part that reaches past the right support. | Above 0, finite. |
| `beam.args[2]` | `double` | force | The force. Positive means down. | Any finite number. |
| `beam.args[3]` | `double` | none | Not used. | Ignored. |

- **Result:** Nothing is computed yet. The beam is the struct `rm_beams_beam`. Pass it to `rm_beams_reactions`, `rm_beams_at`, `rm_beams_extremes` or `rm_beams_search_extremes`. The example prints the status and the four reaction values.

- **Errors:** The first function that gets the beam checks the inputs. It returns code 1 (`RM_BEAMS_INVALID_INPUT`) when an input is not a finite number or breaks a limit above, or when `kind` is unknown. The position in the code is 0 (the `beam` argument), and `detail.field` names the input (for example `span`). Correct that input.

- **Example:**

```c
const rm_beams_beam b = {RM_BEAMS_OVERHANG_POINT, {6, 2, 10, 0}};
rm_beams_reactions_t r;
int32_t s = rm_beams_reactions(&b, &r, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", (int)s, r.force_a, r.force_b, r.moment_a, r.moment_b);
```

```text
0 -3.33333333333333 13.3333333333333 0 0
```

- **Method:** Uses the standard textbook equations for a beam with one overhang and a force at its tip.

### `overhang_uniform` (`RM_BEAMS_OVERHANG_UNIFORM`)

- **In plain words:** Answers: what happens in a beam that rests on two supports and reaches past the right one, when an even load covers the whole beam? Use it for a roof beam that sticks out over a porch.

- **Call:**

```c
rm_beams_beam b = {RM_BEAMS_OVERHANG_UNIFORM, {span, overhang, w}};  /* then pass &b to a function */
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam.kind` | `uint32_t` | none | The kind of beam. Use `RM_BEAMS_OVERHANG_UNIFORM`. | A kind from the table of kinds. |
| `beam.args[0]` | `double` | length | Length of the beam between its supports. | Above 0, finite. |
| `beam.args[1]` | `double` | length | Length of the part that reaches past the right support. | Above 0, finite. |
| `beam.args[2]` | `double` | force per length | The load for each unit of length (for a triangular load, its largest value). Positive means down. | Any finite number. |
| `beam.args[3]` | `double` | none | Not used. | Ignored. |

- **Result:** Nothing is computed yet. The beam is the struct `rm_beams_beam`. Pass it to `rm_beams_reactions`, `rm_beams_at`, `rm_beams_extremes` or `rm_beams_search_extremes`. The example prints the status and the four reaction values.

- **Errors:** The first function that gets the beam checks the inputs. It returns code 1 (`RM_BEAMS_INVALID_INPUT`) when an input is not a finite number or breaks a limit above, or when `kind` is unknown. The position in the code is 0 (the `beam` argument), and `detail.field` names the input (for example `span`). Correct that input.

- **Example:**

```c
const rm_beams_beam b = {RM_BEAMS_OVERHANG_UNIFORM, {6, 2, 10, 0}};
rm_beams_reactions_t r;
int32_t s = rm_beams_reactions(&b, &r, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", (int)s, r.force_a, r.force_b, r.moment_a, r.moment_b);
```

```text
0 26.6666666666667 53.3333333333333 0 0
```

- **Method:** Uses the standard textbook equations for a beam with one overhang and an even load. This type has no exact extremes, so use `search_extremes`.

### `loaded_beam`

- **In plain words:** Answers: what happens in a beam that carries many loads at the same time? Use it when one load type is not enough. It adds the effect of each load.

- **Call:**

```c
rm_beams_loaded_beam b = {length, supports, loads, count};
rm_beams_loaded_reactions(&b, &out, detail);
rm_beams_loaded_at(&b, x, e, i, &out, detail);
rm_beams_loaded_extremes(&b, e, i, &out, detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `double` | length | Length of the beam. | Above 0, finite. |
| `supports` | `uint32_t` | none | How the beam is held: `RM_BEAMS_SIMPLE_SIMPLE` 0, `RM_BEAMS_FIXED_FREE` 1, `RM_BEAMS_FIXED_FIXED` 2 or `RM_BEAMS_FIXED_SIMPLE` 3. | One of these four codes. |
| `loads` | `const rm_beams_load *` | none | An array of `count` loads. Each has `kind` and `args[4]`: `RM_BEAMS_LOAD_POINT` 0 `{a, p}`, `RM_BEAMS_LOAD_COUPLE` 1 `{a, m}` or `RM_BEAMS_LOAD_DISTRIBUTED` 2 `{a1, a2, w1, w2}`. | May be null only when `count` is 0. Positions from 0 up to the length. For a distributed load `a2` is above `a1`. All finite. |
| `count` | `size_t` | none | Number of loads. | May be 0. |
| `out` | `rm_beams_reactions_t` or `rm_beams_response` or `rm_beams_extremes_t *` | none | Where the function writes the result. | Not null. Must not overlap an input. |
| `detail` | `rm_beams_error_detail *` | none | Where the function writes the error detail. | May be null. |

- **Result:** The same result structs as for a single load: `rm_beams_reactions_t` (`force_a`, `force_b`, `moment_a`, `moment_b`), `rm_beams_response` (`shear`, `moment`, `slope`, `deflection`) and `rm_beams_extremes_t` (`moment_value`, `moment_x`, `deflection_value`, `deflection_x`). The caller owns the `loads` array and must keep it valid during the call.

- **Errors:** Code 1 when `length` is not finite or is 0 or less, a load number is not finite, a position is outside the beam, or a distributed load ends before it starts. Code 4 when `loads` is null and `count` is not 0. Correct the input. The error names `loads` or `length` at position 0.

- **Example:**

```c
const rm_beams_load loads[2] = {{RM_BEAMS_LOAD_POINT, {2.0, 10.0, 0.0, 0.0}},
                                {RM_BEAMS_LOAD_DISTRIBUTED, {0.0, 6.0, 4.0, 4.0}}};
const rm_beams_loaded_beam b = {6.0, RM_BEAMS_FIXED_FIXED, loads, 2};
rm_beams_reactions_t r;
int32_t s = rm_beams_loaded_reactions(&b, &r, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", (int)s, r.force_a, r.force_b, r.moment_a, r.moment_b);
```

```text
0 19.4074074074074 14.5925925925926 -20.8888888888889 -16.4444444444444
```

- **Method:** Adds the effect of each load with the superposition rule: the effects of single loads add up.

### `influence_reaction_a`

- **In plain words:** Answers: how much of a moving weight does the left support carry? You get a number for each place of the weight. Multiply it by the weight.

- **Call:**

```c
int32_t rm_beams_influence_reaction_a(double span, double load_x, double *out, rm_beams_error_detail *detail);
/* single precision: rm_beams_influence_reaction_a_f32 with float */
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `double` | length | Length of the beam between its supports. | Above 0, finite. |
| `load_x` | `double` | length | Where the unit force is, from the left support. | From 0 up to the span. |
| `out` | `double *` | none | Where the function writes the result. | Not null. Must not overlap an input. |
| `detail` | `rm_beams_error_detail *` | none | Where the function writes the error detail. | May be null. |

- **Result:** One `double`: the part of a unit force that the left support carries. 1 means all of it.

- **Errors:** Code 1 when `span` is 0 or less or not finite, or another input is outside the span or not finite. The code gives the position of the wrong argument. Correct that input. Code 4 when `out` is null.

- **Example:**

```c
double v;
int32_t s = rm_beams_influence_reaction_a(6, 2, &v, NULL);
printf("%d %.15g\n", (int)s, v);
```

```text
0 0.666666666666667
```

- **Method:** Uses the statics of a simple span: the two supports share the force by the distance to the force.

### `influence_reaction_b`

- **In plain words:** Answers: how much of a moving weight does the right support carry? You get a number for each place of the weight. Multiply it by the weight.

- **Call:**

```c
int32_t rm_beams_influence_reaction_b(double span, double load_x, double *out, rm_beams_error_detail *detail);
/* single precision: rm_beams_influence_reaction_b_f32 with float */
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `double` | length | Length of the beam between its supports. | Above 0, finite. |
| `load_x` | `double` | length | Where the unit force is, from the left support. | From 0 up to the span. |
| `out` | `double *` | none | Where the function writes the result. | Not null. Must not overlap an input. |
| `detail` | `rm_beams_error_detail *` | none | Where the function writes the error detail. | May be null. |

- **Result:** One `double`: the part of a unit force that the right support carries.

- **Errors:** Code 1 when `span` is 0 or less or not finite, or another input is outside the span or not finite. The code gives the position of the wrong argument. Correct that input. Code 4 when `out` is null.

- **Example:**

```c
double v;
int32_t s = rm_beams_influence_reaction_b(6, 2, &v, NULL);
printf("%d %.15g\n", (int)s, v);
```

```text
0 0.333333333333333
```

- **Method:** Uses the statics of a simple span: the two supports share the force by the distance to the force.

### `influence_shear`

- **In plain words:** Answers: how much shear (the sideways cutting force) does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

- **Call:**

```c
int32_t rm_beams_influence_shear(double span, double section, double load_x, double *out, rm_beams_error_detail *detail);
/* single precision: rm_beams_influence_shear_f32 with float */
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `double` | length | Length of the beam between its supports. | Above 0, finite. |
| `section` | `double` | length | The place that you look at, from the left support. | From 0 up to the span. |
| `load_x` | `double` | length | Where the unit force is, from the left support. | From 0 up to the span. |
| `out` | `double *` | none | Where the function writes the result. | Not null. Must not overlap an input. |
| `detail` | `rm_beams_error_detail *` | none | Where the function writes the error detail. | May be null. |

- **Result:** One `double`: the shear at the section for one unit force.

- **Errors:** Code 1 when `span` is 0 or less or not finite, or another input is outside the span or not finite. The code gives the position of the wrong argument. Correct that input. Code 4 when `out` is null.

- **Example:**

```c
double v;
int32_t s = rm_beams_influence_shear(6, 3, 2, &v, NULL);
printf("%d %.15g\n", (int)s, v);
```

```text
0 -0.333333333333333
```

- **Method:** Uses the statics of a simple span: the shear is the left support force, less the unit force when it is left of the section.

### `influence_moment`

- **In plain words:** Answers: how much bending moment does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

- **Call:**

```c
int32_t rm_beams_influence_moment(double span, double section, double load_x, double *out, rm_beams_error_detail *detail);
/* single precision: rm_beams_influence_moment_f32 with float */
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `double` | length | Length of the beam between its supports. | Above 0, finite. |
| `section` | `double` | length | The place that you look at, from the left support. | From 0 up to the span. |
| `load_x` | `double` | length | Where the unit force is, from the left support. | From 0 up to the span. |
| `out` | `double *` | none | Where the function writes the result. | Not null. Must not overlap an input. |
| `detail` | `rm_beams_error_detail *` | none | Where the function writes the error detail. | May be null. |

- **Result:** One `double`: the bending moment at the section for one unit force, in length units.

- **Errors:** Code 1 when `span` is 0 or less or not finite, or another input is outside the span or not finite. The code gives the position of the wrong argument. Correct that input. Code 4 when `out` is null.

- **Example:**

```c
double v;
int32_t s = rm_beams_influence_moment(6, 3, 2, &v, NULL);
printf("%d %.15g\n", (int)s, v);
```

```text
0 1
```

- **Method:** Uses the statics of a simple span: the moment is the moment of the forces on one side of the section.

### `influence_deflection`

- **In plain words:** Answers: how far does the beam bend at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

- **Call:**

```c
int32_t rm_beams_influence_deflection(double span, double section, double load_x, double e, double i, double *out, rm_beams_error_detail *detail);
/* single precision: rm_beams_influence_deflection_f32 with float */
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `double` | length | Length of the beam between its supports. | Above 0, finite. |
| `section` | `double` | length | The place that you look at, from the left support. | From 0 up to the span. |
| `load_x` | `double` | length | Where the unit force is, from the left support. | From 0 up to the span. |
| `e` | `double` | force per area | Modulus of elasticity (stiffness of the material). | Above 0, finite. |
| `i` | `double` | length to the 4th power | Second moment of area (stiffness of the cross-section shape). | Above 0, finite. |
| `out` | `double *` | none | Where the function writes the result. | Not null. Must not overlap an input. |
| `detail` | `rm_beams_error_detail *` | none | Where the function writes the error detail. | May be null. |

- **Result:** One `double`: the deflection at the section for one unit force. A downward force gives a negative value.

- **Errors:** Code 1 when `span` is 0 or less or not finite, or another input is outside the span or not finite. The code gives the position of the wrong argument. Correct that input. Code 4 when `out` is null. Code 1 also when `e` or `i` is 0 or less.

- **Example:**

```c
double v;
int32_t s = rm_beams_influence_deflection(6, 3, 2, 2.1e+08, 8e-05, &v, NULL);
printf("%d %.15g\n", (int)s, v);
```

```text
0 -0.000228174603174603
```

- **Method:** Uses the textbook equations of a simply supported beam with one point force.

### `influence_slope`

- **In plain words:** Answers: how much is the beam tilted at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

- **Call:**

```c
int32_t rm_beams_influence_slope(double span, double section, double load_x, double e, double i, double *out, rm_beams_error_detail *detail);
/* single precision: rm_beams_influence_slope_f32 with float */
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `double` | length | Length of the beam between its supports. | Above 0, finite. |
| `section` | `double` | length | The place that you look at, from the left support. | From 0 up to the span. |
| `load_x` | `double` | length | Where the unit force is, from the left support. | From 0 up to the span. |
| `e` | `double` | force per area | Modulus of elasticity (stiffness of the material). | Above 0, finite. |
| `i` | `double` | length to the 4th power | Second moment of area (stiffness of the cross-section shape). | Above 0, finite. |
| `out` | `double *` | none | Where the function writes the result. | Not null. Must not overlap an input. |
| `detail` | `rm_beams_error_detail *` | none | Where the function writes the error detail. | May be null. |

- **Result:** One `double`: the slope at the section for one unit force, in radians.

- **Errors:** Code 1 when `span` is 0 or less or not finite, or another input is outside the span or not finite. The code gives the position of the wrong argument. Correct that input. Code 4 when `out` is null. Code 1 also when `e` or `i` is 0 or less.

- **Example:**

```c
double v;
int32_t s = rm_beams_influence_slope(6, 3, 2, 2.1e+08, 8e-05, &v, NULL);
printf("%d %.15g\n", (int)s, v);
```

```text
0 1.65343915343915e-05
```

- **Method:** Uses the textbook equations of a simply supported beam with one point force.

### `moving_max_moment_at`

- **In plain words:** Answers: what is the largest bending moment at one chosen section when a train of wheel loads drives over a beam? Use it to check one place of a bridge.

- **Call:**

```c
int32_t rm_beams_moving_max_moment_at(double span, double section, const double *axles, size_t axle_count, const double *spacings, size_t spacing_count, rm_beams_moving_moment *out, rm_beams_error_detail *detail);
/* single precision: rm_beams_moving_max_moment_at_f32 */
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `double` | length | Length of the beam between its supports. | Above 0, finite. |
| `section` | `double` | length | The place that you look at, from the left support. | From 0 up to the span. |
| `axles` | `const double *` | force | The forces of the axles, front axle first. | Not null when `axle_count` is above 0; each is 0 or more, finite. At least one axle. |
| `axle_count` | `size_t` | none | Number of axles. | At least 1. |
| `spacings` | `const double *` | length | Distances between neighbouring axles. They are not positions. | Each above 0, finite. |
| `spacing_count` | `size_t` | none | Number of spacings. | One fewer than `axle_count`. |
| `out` | `rm_beams_moving_moment *` | none | Where the function writes the result. | Not null. Must not overlap an input. |
| `detail` | `rm_beams_error_detail *` | none | Where the function writes the error detail. | May be null. |

- **Result:** `rm_beams_moving_moment`: `value` (the largest moment, force times length), `section` (where it is) and `front` (the position of the first axle), all `double`.

- **Errors:** Code 1 when an input is not valid or the train is empty. Code 2 (`RM_BEAMS_LENGTH_MISMATCH`) when `spacing_count` is not `axle_count - 1`; `detail.expected` and `detail.found` give the counts (`detail.set` is 3). Code 3 (`RM_BEAMS_NO_VALUE`) when the result is not finite. Correct the wrong input. The caller owns the arrays.

- **Example:**

```c
const double axles[3] = {8.0, 32.0, 32.0};
const double spacings[2] = {14.0, 14.0};
rm_beams_moving_moment mm;
int32_t s = rm_beams_moving_max_moment_at(10.0, 5.0, axles, 3, spacings, 2, &mm, NULL);
printf("%d %.15g %.15g %.15g\n", (int)s, mm.value, mm.section, mm.front);
```

```text
0 80 5 19
```

- **Method:** Tries the train at the places where an axle is at the section or at a support, and keeps the largest moment.

### `moving_max_moment`

- **In plain words:** Answers: what is the largest bending moment anywhere in the beam when a train of wheel loads drives over it, and where is it? The answer is not always at the middle.

- **Call:**

```c
int32_t rm_beams_moving_max_moment(double span, const double *axles, size_t axle_count, const double *spacings, size_t spacing_count, rm_beams_moving_moment *out, rm_beams_error_detail *detail);
/* single precision: rm_beams_moving_max_moment_f32 */
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `double` | length | Length of the beam between its supports. | Above 0, finite. |
| `axles` | `const double *` | force | The forces of the axles, front axle first. | Not null when `axle_count` is above 0; each is 0 or more, finite. At least one axle. |
| `axle_count` | `size_t` | none | Number of axles. | At least 1. |
| `spacings` | `const double *` | length | Distances between neighbouring axles. They are not positions. | Each above 0, finite. |
| `spacing_count` | `size_t` | none | Number of spacings. | One fewer than `axle_count`. |
| `out` | `rm_beams_moving_moment *` | none | Where the function writes the result. | Not null. Must not overlap an input. |
| `detail` | `rm_beams_error_detail *` | none | Where the function writes the error detail. | May be null. |

- **Result:** `rm_beams_moving_moment`: `value` (the largest moment, force times length), `section` (where it is) and `front` (the position of the first axle), all `double`.

- **Errors:** Code 1 when an input is not valid or the train is empty. Code 2 (`RM_BEAMS_LENGTH_MISMATCH`) when `spacing_count` is not `axle_count - 1`; `detail.expected` and `detail.found` give the counts (`detail.set` is 3). Code 3 (`RM_BEAMS_NO_VALUE`) when the result is not finite. Correct the wrong input. The caller owns the arrays.

- **Example:**

```c
const double axles[3] = {8.0, 32.0, 32.0};
const double spacings[2] = {14.0, 14.0};
rm_beams_moving_moment mm;
int32_t s = rm_beams_moving_max_moment(10.0, axles, 3, spacings, 2, &mm, NULL);
printf("%d %.15g %.15g %.15g\n", (int)s, mm.value, mm.section, mm.front);
```

```text
0 80 5 19
```

- **Method:** Searches the places of the train that can give the largest moment and keeps the largest one.

### `continuous_span_ends`

- **In plain words:** Answers: what bending moments and shear forces act at the supports of a beam that lies over three or more supports? Use it for a floor beam that rests on several walls.

- **Call:**

```c
int32_t rm_beams_continuous_span_ends(const rm_beams_span_load *spans, size_t n, rm_beams_span_ends *out, rm_beams_error_detail *detail);
/* single precision: rm_beams_continuous_span_ends_f32 */
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `spans` | `const rm_beams_span_load *` | none | An array of `n` spans. Each has `length` (above 0), `w` (even load for each unit of length, positive down), `p` (one point force, positive down, 0 for none) and `a` (where `p` acts, from the left support of that span, from 0 up to `length`). The outer two supports are simple. | Not null when `n` is above 0; all finite. |
| `n` | `size_t` | none | Number of spans. | From 1 to 16. |
| `out` | `rm_beams_span_ends *` | none | An array with room for `n` items. | Not null. |
| `detail` | `rm_beams_error_detail *` | none | Where the function writes the error detail. | May be null. |

- **Result:** `n` items of `rm_beams_span_ends`, one for each span: `moment_left`, `moment_right`, `shear_left`, `shear_right` (`double`). Moments are force times length. Shears are forces.

- **Errors:** Code 1 when `n` is 0 or more than 16 (position 0, `spans`), a length is 0 or less, a number is not finite or `a` is outside its span. Code 3 when a result is not finite. Code 4 when `spans` is null and `n` is not 0. Correct the input. The code does not say which array item is wrong.

- **Example:**

```c
const rm_beams_span_load spans[2] = {{4.0, 3.0, 0.0, 0.0}, {4.0, 3.0, 0.0, 0.0}};
rm_beams_span_ends ends[2];
int32_t s = rm_beams_continuous_span_ends(spans, 2, ends, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", (int)s, ends[0].moment_left, ends[0].moment_right, ends[0].shear_left, ends[0].shear_right);
```

```text
0 0 -6 4.5 -7.5
```

- **Method:** Uses the three-moment equation: a set of equations that links the moments at neighbouring supports.

### `continuous_at`

- **In plain words:** Answers: what are shear, moment, slope and deflection at one place of a beam over several supports?

- **Call:**

```c
int32_t rm_beams_continuous_at(const rm_beams_span_load *spans, size_t n, size_t span, double x, double e, double i, rm_beams_response *out, rm_beams_error_detail *detail);
/* single precision: rm_beams_continuous_at_f32 */
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `spans` | `const rm_beams_span_load *` | none | An array of `n` spans. Each has `length` (above 0), `w` (even load for each unit of length, positive down), `p` (one point force, positive down, 0 for none) and `a` (where `p` acts, from the left support of that span, from 0 up to `length`). The outer two supports are simple. | Not null when `n` is above 0; all finite. |
| `n` | `size_t` | none | Number of spans. | From 1 to 16. |
| `span` | `size_t` | none | The number of the span, counted from 0. | Below `n`. |
| `x` | `double` | length | The place, from the left end. | From 0 up to the length, finite. |
| `e` | `double` | force per area | Modulus of elasticity (stiffness of the material). | Above 0, finite. |
| `i` | `double` | length to the 4th power | Second moment of area (stiffness of the cross-section shape). | Above 0, finite. |
| `out` | `rm_beams_response *` | none | Where the function writes the result. | Not null. Must not overlap an input. |
| `detail` | `rm_beams_error_detail *` | none | Where the function writes the error detail. | May be null. |

- **Result:** `rm_beams_response`: `shear` (force), `moment` (force times length), `slope` (radians) and `deflection` (length), all `double`.

- **Errors:** Code 1 when `n` is 0 or more than 16 (position 0, `spans`), a length is 0 or less, a number is not finite or `a` is outside its span. Code 3 when a result is not finite. Code 4 when `spans` is null and `n` is not 0. Correct the input. The code does not say which array item is wrong. Code 1 also when `span` is not below `n`, `x` is outside the span, or `e` or `i` is 0 or less.

- **Example:**

```c
const rm_beams_span_load spans[2] = {{4.0, 3.0, 0.0, 0.0}, {4.0, 3.0, 0.0, 0.0}};
rm_beams_response r;
int32_t s = rm_beams_continuous_at(spans, 2, 0, 2.0, 210e6, 8.0e-5, &r, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", (int)s, r.shear, r.moment, r.slope, r.deflection);
```

```text
0 -1.5 3 5.95238095238095e-05 -0.000238095238095238
```

- **Method:** Solves the three-moment equation for all spans, then adds the effect of the loads on the chosen span.

### `continuous_extremes`

- **In plain words:** Answers: what is the largest bending moment, and the largest bend, in each span of a beam over several supports, and where are they?

- **Call:**

```c
int32_t rm_beams_continuous_extremes(const rm_beams_span_load *spans, size_t n, double e, double i, rm_beams_extremes_t *out, rm_beams_error_detail *detail);
/* single precision: rm_beams_continuous_extremes_f32 */
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `spans` | `const rm_beams_span_load *` | none | An array of `n` spans. Each has `length` (above 0), `w` (even load for each unit of length, positive down), `p` (one point force, positive down, 0 for none) and `a` (where `p` acts, from the left support of that span, from 0 up to `length`). The outer two supports are simple. | Not null when `n` is above 0; all finite. |
| `n` | `size_t` | none | Number of spans. | From 1 to 16. |
| `e` | `double` | force per area | Modulus of elasticity (stiffness of the material). | Above 0, finite. |
| `i` | `double` | length to the 4th power | Second moment of area (stiffness of the cross-section shape). | Above 0, finite. |
| `out` | `rm_beams_extremes_t *` | none | An array with room for `n` items. | Not null. |
| `detail` | `rm_beams_error_detail *` | none | Where the function writes the error detail. | May be null. |

- **Result:** `n` items of `rm_beams_extremes_t`, one for each span: `moment_value`, `moment_x`, `deflection_value`, `deflection_x`.

- **Errors:** Code 1 when `n` is 0 or more than 16 (position 0, `spans`), a length is 0 or less, a number is not finite or `a` is outside its span. Code 3 when a result is not finite. Code 4 when `spans` is null and `n` is not 0. Correct the input. The code does not say which array item is wrong. Code 1 also when `e` or `i` is 0 or less.

- **Example:**

```c
const rm_beams_span_load spans[2] = {{4.0, 3.0, 0.0, 0.0}, {4.0, 3.0, 0.0, 0.0}};
rm_beams_extremes_t x[2];
int32_t s = rm_beams_continuous_extremes(spans, 2, 210e6, 8.0e-5, x, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", (int)s, x[0].moment_value, x[0].moment_x, x[0].deflection_value, x[0].deflection_x);
```

```text
0 -6 4 -0.00024759413055217 1.68614066163451
```

- **Method:** Solves the three-moment equation, then searches each span for its peaks.

### `search_extremes`

- **In plain words:** Answers: where is the bending moment largest, and where does the beam bend most? Use it for a beam type that has no exact answer.

- **Call:**

```c
int32_t rm_beams_search_extremes(const rm_beams_beam *beam, double e, double i, const double *couples, size_t count, rm_beams_extremes_t *out, rm_beams_error_detail *detail);
/* single precision: rm_beams_search_extremes_f32 */
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam` | `const rm_beams_beam *` | none | The beam: `kind` and `args[4]`. See the table of kinds. | Not null. |
| `e` | `double` | force per area | Modulus of elasticity (stiffness of the material). | Above 0, finite. |
| `i` | `double` | length to the 4th power | Second moment of area (stiffness of the cross-section shape). | Above 0, finite. |
| `couples` | `const double *` | length | The positions of all couples on the beam. If you leave one out, the search can miss a peak. | Each from 0 up to the length. May be null when `count` is 0. |
| `count` | `size_t` | none | Number of couples. | May be 0. |
| `out` | `rm_beams_extremes_t *` | none | Where the function writes the result. | Not null. Must not overlap an input. |
| `detail` | `rm_beams_error_detail *` | none | Where the function writes the error detail. | May be null. |

- **Result:** `rm_beams_extremes_t`: `moment_value` (force times length), `moment_x`, `deflection_value` (length), `deflection_x` (length). Each position is from the left end.

- **Errors:** Code 1 when `e` or `i` is 0 or less or not finite, a couple position is outside the beam, or the beam is not valid. Code 3 when a result is not finite. Code 4 when `couples` is null and `count` is not 0. The code gives the position of the wrong argument.

- **Example:**

```c
const rm_beams_beam b = {RM_BEAMS_SIMPLE_POINT, {6.0, 2.0, 10.0, 0.0}};
const double couples[1] = {2.0};
rm_beams_extremes_t x;
int32_t s = rm_beams_search_extremes(&b, 210e6, 8.0e-5, couples, 1, &x, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", (int)s, x.moment_value, x.moment_x, x.deflection_value, x.deflection_x);
```

```text
0 13.3333333333333 2 -0.00230404678921404 2.7340136762891
```

- **Method:** Looks at many points of the beam and refines the best ones. It can miss two peaks very close together.

### `reactions`

- **In plain words:** Answers: how hard does each support push or hold the beam? Use it to size a post or a bolt.

- **Call:**

```c
int32_t rm_beams_reactions(const rm_beams_beam *beam, rm_beams_reactions_t *out, rm_beams_error_detail *detail);
/* single precision: rm_beams_reactions_f32; loaded beam: rm_beams_loaded_reactions */
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam` | `const rm_beams_beam *` | none | The beam: `kind` and `args[4]`. See the table of kinds. | Not null. |
| `out` | `rm_beams_reactions_t *` | none | Where the function writes the result. | Not null. Must not overlap an input. |
| `detail` | `rm_beams_error_detail *` | none | Where the function writes the error detail. | May be null. |

- **Result:** `rm_beams_reactions_t`: `force_a` and `force_b` (force, positive up), `moment_a` and `moment_b` (force times length; the holding moments of fixed ends, 0 for simple supports).

- **Errors:** Code 1 when the beam is not valid (position 0). Code 3 when a result is not finite. Code 4 when `beam` or `out` is null. Correct the beam inputs.

- **Example:**

```c
const rm_beams_beam b = {RM_BEAMS_SIMPLE_POINT, {6.0, 2.0, 10.0, 0.0}};
rm_beams_reactions_t r;
int32_t s = rm_beams_reactions(&b, &r, NULL);
printf("%d %.15g %.15g\n", (int)s, r.force_a, r.force_b);
```

```text
0 6.66666666666667 3.33333333333333
```

- **Method:** Uses the statics of the beam and the textbook equations of its type.

### `at`

- **In plain words:** Answers: what are shear, bending moment, slope and deflection at one place of the beam? Use it to draw a diagram.

- **Call:**

```c
int32_t rm_beams_at(const rm_beams_beam *beam, double x, double e, double i, rm_beams_response *out, rm_beams_error_detail *detail);
/* single precision: rm_beams_at_f32; loaded beam: rm_beams_loaded_at */
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam` | `const rm_beams_beam *` | none | The beam: `kind` and `args[4]`. See the table of kinds. | Not null. |
| `x` | `double` | length | The place, from the left end. | From 0 up to the length, finite. |
| `e` | `double` | force per area | Modulus of elasticity (stiffness of the material). | Above 0, finite. |
| `i` | `double` | length to the 4th power | Second moment of area (stiffness of the cross-section shape). | Above 0, finite. |
| `out` | `rm_beams_response *` | none | Where the function writes the result. | Not null. Must not overlap an input. |
| `detail` | `rm_beams_error_detail *` | none | Where the function writes the error detail. | May be null. |

- **Result:** `rm_beams_response`: `shear` (force), `moment` (force times length), `slope` (radians) and `deflection` (length). A downward load gives a negative deflection.

- **Errors:** Code 1 when `x` is outside the beam or not finite, `e` or `i` is 0 or less or not finite, or the beam is not valid. Code 3 when a result is not finite. Code 4 for a null pointer. The code gives the position of the wrong argument.

- **Example:**

```c
const rm_beams_beam b = {RM_BEAMS_SIMPLE_POINT, {6.0, 2.0, 10.0, 0.0}};
rm_beams_response r;
int32_t s = rm_beams_at(&b, 3.0, 210e6, 8.0e-5, &r, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", (int)s, r.shear, r.moment, r.slope, r.deflection);
```

```text
0 -3.33333333333333 10 0.000165343915343915 -0.00228174603174603
```

- **Method:** Evaluates the textbook equations of the beam type at `x`.

### `extremes`

- **In plain words:** Answers: what is the largest bending moment, and the largest bend, of this beam, and where are they? Types that have an exact form give it directly.

- **Call:**

```c
int32_t rm_beams_extremes(const rm_beams_beam *beam, double e, double i, rm_beams_extremes_t *out, rm_beams_error_detail *detail);
/* single precision: rm_beams_extremes_f32; loaded beam: rm_beams_loaded_extremes */
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam` | `const rm_beams_beam *` | none | The beam: `kind` and `args[4]`. See the table of kinds. | Not null. |
| `e` | `double` | force per area | Modulus of elasticity (stiffness of the material). | Above 0, finite. |
| `i` | `double` | length to the 4th power | Second moment of area (stiffness of the cross-section shape). | Above 0, finite. |
| `out` | `rm_beams_extremes_t *` | none | Where the function writes the result. | Not null. Must not overlap an input. |
| `detail` | `rm_beams_error_detail *` | none | Where the function writes the error detail. | May be null. |

- **Result:** `rm_beams_extremes_t`: `moment_value` (force times length), `moment_x` (length), `deflection_value` (length), `deflection_x` (length).

- **Errors:** Code 1 when `e` or `i` is 0 or less or not finite, or the beam is not valid. Code 3 when a result is not finite. Code 4 for a null pointer.

- **Example:**

```c
const rm_beams_beam b = {RM_BEAMS_SIMPLE_POINT, {6.0, 2.0, 10.0, 0.0}};
rm_beams_extremes_t x;
int32_t s = rm_beams_extremes(&b, 210e6, 8.0e-5, &x, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", (int)s, x.moment_value, x.moment_x, x.deflection_value, x.deflection_x);
```

```text
0 13.3333333333333 2 -0.00230404678921404 2.7340136762891
```

- **Method:** Uses the exact textbook equations for the peak of that beam type. Types without this method use `search_extremes`.

### `beam_check`

- **In plain words:** Answers: what do the supports carry, how large is the shear, where and how large are the moment and the deflection, and how large is the bending stress? One call gives one record, so you do not select and join small functions.

- **Call:** `rm_beams_beam_check(length, case_kind, a, load, e, i, extreme_fibre, &out, &detail)`; the single precision form is `rm_beams_beam_check_f32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `double` | length | Length of the beam. | Above 0, finite. |
| `case_kind` | `int32_t` | none | One of `RM_BEAMS_CASE_SIMPLE_POINT`, `RM_BEAMS_CASE_SIMPLE_UNIFORM`, `RM_BEAMS_CASE_CANTILEVER_POINT`, `RM_BEAMS_CASE_CANTILEVER_UNIFORM`, `RM_BEAMS_CASE_FIXED_POINT`, `RM_BEAMS_CASE_FIXED_UNIFORM`, `RM_BEAMS_CASE_PROPPED_POINT`, `RM_BEAMS_CASE_PROPPED_UNIFORM`. | A constant of the list. |
| `a` | `double` | length | Where the force acts, from the left end. Ignored for a uniform case. | From 0 up to `length`, finite. |
| `load` | `double` | force, or force per length | The force `p` of a point case, or the load `w` of a uniform case. Positive means down. | Any finite number. |
| `e` | `double` | force per area | Modulus of elasticity. | Above 0, finite. |
| `i` | `double` | length to the fourth power | Second moment of area. | Above 0, finite. |
| `extreme_fibre` | `double` | length | Distance from the neutral axis to the outer edge. | Above 0, finite. |
| `out` | `rm_beams_beam_check_t *` | none | Where the record goes. | Not null. |
| `detail` | `rm_beams_error_detail *` | none | Where the error detail goes. | Null, or a valid pointer. |

- **Result:** `rm_beams_beam_check_t`: `force_a`, `force_b`, `moment_a`, `moment_b`, `largest_shear`, `moment_value`, `moment_x`, `deflection_value`, `deflection_x`, `stress`, `span_ratio` and the flag `has_span_ratio`. `span_ratio` is NaN and `has_span_ratio` is 0 when the deflection is 0. A downward load gives a negative deflection.
- **Errors:** The code is not 0 when an input is not finite or is outside its limits (the error names the argument: `length`, `a`, `p` or `w`, `e`, `i`, `extreme_fibre`), or a result is not finite. A null `out` gives `RM_BEAMS_NULL_POINTER`.
- **Uncertainty:** Plain numbers only. A caller with measured inputs uses the measured beam types (`new_u`, `reactions_u`, `extremes_u`) where the language has them.
- **Example:**

```c
rm_beams_beam_check_t r;
int32_t s = rm_beams_beam_check(6.0, RM_BEAMS_CASE_SIMPLE_UNIFORM, 0.0, 10000.0, 210e9, 8.356e-5, 0.15, &r, NULL);
printf("%d %.9g %.9g %.9g %d\n", (int)s, r.force_a, r.moment_value, r.largest_shear, r.has_span_ratio);
```

- **Method:** Joins the single functions of this library; no formula is written twice.

## Errors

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

## Number types

- The `double` functions use f64 arithmetic. A function with the ending `_f32` takes and gives `float` and uses f32 arithmetic.
- The library has no units. Use one consistent set of units for every input, for example metres and kilonewtons.
- The C library has no state. A returned code can be passed to and decoded on any thread.

These sign rules (S1 to S7) hold for every function:

- S1: x is measured from the left end of the beam, 0 <= x <= length.
- S2: a positive point force p and distributed load w act downward; a positive couple m is clockwise.
- S3: a support force (force_a, force_b) is positive upward.
- S4: shear V sums the upward forces left of the section (dM/dx = V).
- S5: a positive bending moment M is sagging; moment_a and moment_b are the moments at fixed supports.
- S6: a positive deflection is upward, and E I * deflection'' = M.
- S7: the slope is the derivative of the deflection (radians, positive counterclockwise).

## Accuracy

Every function gives the same bits as the Rust library. The test of this library runs each case through the C functions and compares the result with a native Rust run, for f64 and for f32. The Rust library was compared with an 80-digit reference calculation and with exact rational statics. The report with the largest error of each function is at [docs/validation-report.json](https://github.com/ricemath/ricemath-beams/blob/main/docs/validation-report.json). The largest error in the report is 1.135 for f64 and 1.123 for f32. The unit is the rounding step of the number type times the size of the result.

Not in this language: influence_reaction_a_batch, influence_reaction_b_batch, influence_shear_batch, influence_moment_batch, BatchError, batch_kernel

The batch functions are in the Rust library only.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-beams/blob/main/CHANGELOG.md).

- Unreleased: no change to the functions. This page now has a section for each function.
- 0.1.1: the C library is in the repository, in no package registry. It has the functions of the Rust library, for f64 and for f32, with error codes and error detail.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-beams/issues).

See [Numbers with an uncertainty](https://github.com/ricemath/ricemath-beams/blob/main/docs/guide/numbers-with-an-uncertainty.md) for plain and uncertain calls,
`near_limit` warnings, unavailable outputs and correlated inputs.

## Technical notes

These notes are for maintainers.

- The library is the crate `capi/`. The header `capi/include/ricemath_beams.h` is written by hand.
- The gate builds `capi/tests/smoke.c` with `-std=c99 -Wall -Wextra -Werror -pedantic`, checks that the header is valid C++11, and builds the example of this page with the static and the shared library.
- The test `node --test capi/tests/readme.mjs` compiles and runs each short example of this page and compares its output with the block after it.
- A `no_std` build of the C library is not made yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
