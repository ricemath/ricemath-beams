# Perl binding

## Status

`perl/` contains Math::RiceMath::Beams 0.1.0. It is not on CPAN and has not been
published. Use it from this checkout. It requires Perl 5.20 or later.

## Why this route

FFI::Platypus 2.00 or later calls the shared [C library](c-api.md), which calls
the Rust core. The binding has no beam formulas or compiled extension of its own.
FFI::Platypus is its only runtime dependency; tests require Test2::V0. The f64 and
f32 results retain the bits of the corresponding native result. The fixture replay
in `perl/t/10-replay.t` checks results, status codes and error details against the
native run in both precisions.

## Setup

From the repository root:

```sh
cargo build --offline --locked --release -j 2 -p ricemath-beams-capi
export PERL5LIB="$PWD/perl/lib${PERL5LIB:+:$PERL5LIB}"
export RICEMATH_BEAMS_LIB="$PWD/target/release/libricemath_beams_capi.so"
perl perl/examples/example.pl
```

Install FFI::Platypus and Test2::V0 through your Perl package manager first.
On macOS the library suffix is `.dylib`. Set `RICEMATH_BEAMS_LIB` to the shared
library's absolute path when using an installed distribution or another build.
Without that variable, the loader looks for the repository's release library.
A missing library raises `Math::RiceMath::Beams::Error::LibraryNotFound`, naming
the configured path and repository fallback. The shared C library must be built
separately; the Perl distribution tarball does not include it.

## API

Import functions explicitly with `use Math::RiceMath::Beams qw(influence_moment);`.
There are no default exports. Arguments are positional, in the order below.
Each `_f32` function accepts the same arguments as its f64 counterpart and rounds
inputs and results through C `float`. Arrays are array references, and records
are hash references. Functions return one scalar, hash reference or array reference
regardless of Perl list context.

| Function | Arguments in order | Result |
|---|---|---|
| `influence_reaction_a`, `influence_reaction_a_f32` | span, load_x | Scalar left reaction per unit downward force |
| `influence_reaction_b`, `influence_reaction_b_f32` | span, load_x | Scalar right reaction per unit downward force |
| `influence_shear`, `influence_shear_f32` | span, section, load_x | Scalar section shear per unit downward force |
| `influence_moment`, `influence_moment_f32` | span, section, load_x | Scalar section moment per unit downward force |
| `influence_deflection`, `influence_deflection_f32` | span, section, load_x, e, i | Scalar section deflection per unit downward force |
| `influence_slope`, `influence_slope_f32` | span, section, load_x, e, i | Scalar section slope per unit downward force |
| `moving_max_moment_at`, `moving_max_moment_at_f32` | span, section, axles, spacings | Moving moment hash |
| `moving_max_moment`, `moving_max_moment_f32` | span, axles, spacings | Moving moment hash |
| `search_extremes`, `search_extremes_f32` | beam, e, i, couples | Extremes hash |
| `continuous_span_ends`, `continuous_span_ends_f32` | spans | Array of span end hashes |
| `continuous_at`, `continuous_at_f32` | spans, span, x, e, i | Response hash; span is a zero-based index, x is local |
| `continuous_extremes`, `continuous_extremes_f32` | spans, e, i | Array of extremes hashes, one per span with local positions |

Record shapes:

| Name | Fields or contents |
|---|---|
| Moving moment | `value`, `section`, `front` |
| Extremes | `moment_value`, `moment_x`, `deflection_value`, `deflection_x` |
| Response | `shear`, `moment`, `slope`, `deflection` |
| Span end | `moment_left`, `moment_right`, `shear_left`, `shear_right` |
| spans | Array of hashes with `length`, `w`, `p`, `a` (uniform load and point force per span) |
| beam | Hash with integer `kind` and `args`, an array of four numbers in constructor order; pad unused entries with zero |
| axles | Array of nonnegative axle forces, front axle first; at least one |
| spacings | Array of positive distances, one fewer than axles; empty for a single axle |
| couples | Array of every applied couple position for the extreme search; empty when none |

The [C beam-kind table](c-api.md#beam-kinds) lists all kind codes and constructor
arguments. For example, `{ kind => 1, args => [6, 10, 0, 0] }` is a simply
supported span of length 6 under a full uniform load of 10. The binding exports
the functions in the table above; use `search_extremes` to evaluate beam extrema.

Use consistent caller-chosen units: lengths in m and forces in kN require `w` in
kN/m, `e` in kN/m² and `i` in m⁴. Positions are measured from the left end.
Positive loads act downward, reactions upward, moments sagging, deflection upward
and slope counterclockwise. Shear and moment at a concentrated action use the
right-side value. Span lengths, `e` and `i` must be positive and finite, positions
must lie within the span, and load values must be finite. The core validates the
inputs in argument order; see [PLAN.md](../PLAN.md) for the complete sign and
input rules.

## Errors

C failures throw objects derived from `Math::RiceMath::Beams::Error`. Catch them
with `eval`, save `$@` immediately, and check `ref $error && $error->isa(...)`, as
in the example. Errors stringify to a message. Subclasses are `InvalidInput`,
`LengthMismatch`, `NoValue`, `NullPointer`, `Panic` and `UnknownError` under that
namespace. `LibraryNotFound` reports failure to locate the shared library.

C error objects provide `status` (the full code), `kind`, `kind_name`, `field`
(the core field name), `reason` and `position` (zero-based C argument index,
including C pointer/count arguments, or -1 when absent). `expected`, `found`,
`index`, `expected_value` and `found_value` return `undef` unless the C detail
sets them. A set value of zero is preserved. `LibraryNotFound` provides a message
rather than C detail. Wrong Perl argument counts and non-array slice arguments
raise ordinary Perl errors. Each call owns a separate C detail record and has no
stored error state.

## Lint and tests

Run the project gate from the repository root:

```sh
nice -n 10 tools/gate.sh
```

Its Perl steps check syntax with `perl -c`, POD with `podchecker`, perlcritic
severity 3 using `perl/.perlcriticrc`, formatting using `perl/.perltidyrc`, and all
tests under `perl/t/` using `prove -I perl/lib -r perl/t`. When needed, a lint
exception must use `## no critic (Policy::Name) -- reason` with a named policy and
an explanation. The gate reports skipped tools or missing test dependencies.

`20-docs.t` runs the example, compares every output line with this document,
checks that the Perl block equals the script, and checks every `@EXPORT_OK` name.
`21-dist.t` copies the distribution into a temporary directory outside the source
tree, checks MANIFEST completeness, and runs `perl Makefile.PL`, `make distcheck`
and `make dist`. It checks the tarball exists and cleans up the temporary copy;
when make is missing it skips with a reason. These packaging commands do not
publish anything. The gate ends with `GATE GREEN` on success.

## Example

Run `perl -I perl/lib perl/examples/example.pl` from the repository root after
setup. These five calls cover influence lines (including f32), moving loads,
beam extrema and continuous beams, followed by one caught input error.

```perl
#!/usr/bin/env perl
use 5.020;
use strict;
use warnings;
use Carp                  qw(croak);
use Math::RiceMath::Beams qw(
    influence_moment influence_reaction_a_f32 moving_max_moment_at
    search_extremes continuous_at
);

# Lengths in m, forces in kN, e in kN/m^2 and i in m^4.
printf "influence moment %.6f\n", influence_moment( 6, 3, 2 );
printf "reaction_f32 %.6f\n",     influence_reaction_a_f32( 6, 2 );
my $moving = moving_max_moment_at( 20, 5, [ 10, 10 ], [2] );
printf "moving %.6f at %.6f front %.6f\n", @{$moving}{qw(value section front)};
my $extremes = search_extremes( { kind => 1, args => [ 6, 10, 0, 0 ] }, 210.0e6, 8.0e-5, [] );
printf "extremes %.6f at %.6f deflection %.6f at %.6f\n",
    @{$extremes}{qw(moment_value moment_x deflection_value deflection_x)};
my $spans    = [ { length => 3, w => 2, p => 0, a => 0 }, { length => 3, w => 2, p => 0, a => 0 } ];
my $response = continuous_at( $spans, 0, 1.5, 210.0e6, 8.0e-5 );
printf "continuous moment %.6f deflection %.6f\n", @{$response}{qw(moment deflection)};

my $success = eval { influence_moment( 0, 0, 0 ); 1; };
if ( !$success ) {
    my $error = $@;
    if ( ref $error && $error->isa('Math::RiceMath::Beams::Error::InvalidInput') ) {
        printf "error %s field %s position %d\n", $error->kind_name, $error->field,
            $error->position;
    }
    else { croak $error; }
}
```

<!-- expected output of perl/examples/example.pl -->
```text
influence moment 1.000000
reaction_f32 0.666667
moving 70.000000 at 5.000000 front 7.000000
extremes 45.000000 at 3.000000 deflection -0.010045 at 3.000000
continuous moment 1.125000 deflection -0.000050
error invalid_input field span position 0
```
