# Numbers with an uncertainty

## Start with a plain call

A 4 m beam rests on two supports. An 8 kN force acts at 2 m.
Find the left reaction and the moment at 1 m. Use E = 2 and I = 3 in
consistent units here; the reaction and moment do not depend on them.

<!-- run: plain -->
```rust
use ricemath_beams::{Beam, SimplePoint};
fn main() {
    let beam = SimplePoint::new(4.0_f64, 2.0, 8.0).unwrap();
    let r = beam.reactions().unwrap();
    let a = beam.at(1.0, 2.0, 3.0).unwrap();
    println!("plain {:.3} {:.3}", r.force_a, a.moment);
}
```

```text
plain 4.000 4.000
```

## Without uncertainty nothing changes

Keep using plain numbers when you want a plain answer. The same signature,
type hints, error messages, return type, result bits and speed stay the same.
There is no new argument and nothing more to install for a plain call.
You can use the whole library without a measured number.

## When to use it

Use a number with an uncertainty when an input comes from a measurement.
Give its value and standard deviation, in the order of the plain call.
`std_dev` has the unit of its input; a temperature standard deviation is a
temperature difference. Zero means exact. All exact inputs give zero output
standard deviation. Negative, infinite or NaN standard deviations are errors
that name `std_dev`.

A standard deviation describes spread, not a guaranteed bound. In this example
the force is 8 kN with standard deviation 0.4 kN. The reaction at A and the
moment at 1 m each depend on half that force. Their standard deviations are
0.2 kN and 0.2 kN m. The uncertain result's value has the same bits as the plain
result. The examples print three decimal places.

## Plain and uncertain calls

Each program has two adjacent blocks: plain first, then uncertain. The force is measured and the other inputs are exact, except where stated. Examples use the installed
language binding. The JavaScript example loads the WebAssembly file from a
local checkout; use your installed module's `load` in an application.

### Rust

<!-- run: rust -->
In Rust, `Measured` is the type of the shared ricemath number crate: the same value goes into the `_u` functions of the other ricemath libraries with no conversion. Read it with `value()` and `std_dev()`. `Measured::new` refuses a bad standard deviation; each `_u` function refuses a value that is not finite.

```rust
use ricemath_beams::{Beam, SimplePoint, uncertain::Measured};
fn main() {
    // Plain.
    let beam = SimplePoint::new(4.0_f64, 2.0, 8.0).unwrap();
    let r = beam.reactions().unwrap();
    let a = beam.at(1.0, 2.0, 3.0).unwrap();
    println!("plain {:.3} {:.3}", r.force_a, a.moment);
    // Uncertain: only the force has a nonzero standard deviation.
    let beam = SimplePoint::new_u(Measured::exact(4.0_f64), Measured::exact(2.0),
                                  Measured::new(8.0, 0.4).unwrap()).unwrap();
    let r = beam.reactions_u().unwrap().force_a.unwrap();
    let a = beam.at_u(Measured::exact(1.0), Measured::exact(2.0),
                      Measured::exact(3.0)).unwrap().moment.unwrap();
    println!("uncertain {:.3} +/- {:.3}; {:.3} +/- {:.3}",
             r.value, r.std_dev, a.value, a.std_dev);
}
```

```text
plain 4.000 4.000
uncertain 4.000 +/- 0.200; 4.000 +/- 0.200
```

### C

<!-- run: c -->
```c
#include <stdio.h>
#include "ricemath_beams_uncertain.h"
int main(void) {
    /* Plain. Kind 0 is a simple beam with a point load. */
    rm_beams_beam beam = {0, {4, 2, 8, 0}};
    rm_beams_reactions_t r;
    rm_beams_response a;
    rm_beams_error_detail detail;
    if (rm_beams_reactions(&beam, &r, &detail) ||
        rm_beams_at(&beam, 1, 2, 3, &a, &detail)) return 1;
    printf("plain %.3f %.3f\n", r.force_a, a.moment);
    /* Uncertain. */
    rm_beams_beam_u measured = {0, {{4, 0}, {2, 0}, {8, 0.4}, {0, 0}}};
    rm_beams_reactions_u_t ur;
    rm_beams_response_u_t ua;
    if (rm_beams_reactions_u(&measured, &ur, &detail) ||
        rm_beams_at_u(&measured, (rm_measured){1, 0}, (rm_measured){2, 0},
                      (rm_measured){3, 0}, &ua, &detail)) return 1;
    if (ur.force_a.note || ua.moment.note) return 2;
    printf("uncertain %.3f +/- %.3f; %.3f +/- %.3f\n",
           ur.force_a.value, ur.force_a.std_dev, ua.moment.value, ua.moment.std_dev);
    return 0;
}
```

```text
plain 4.000 4.000
uncertain 4.000 +/- 0.200; 4.000 +/- 0.200
```

### Go

<!-- run: go -->
```go
package main
import (
    "fmt"
    beams "ricemath.com/beams"
)
func main() {
    // Plain.
    beam, err := beams.NewSimplePoint(4.0, 2.0, 8.0)
    if err != nil { panic(err) }
    r, err := beam.Reactions()
    if err != nil { panic(err) }
    a, err := beam.At(1, 2, 3)
    if err != nil { panic(err) }
    fmt.Printf("plain %.3f %.3f\n", r.ForceA, a.Moment)
    // Uncertain.
    measured, err := beams.NewSimplePointU(beams.Exact(4.0), beams.Exact(2.0),
        beams.Measured[float64]{Value: 8, StdDev: 0.4})
    if err != nil { panic(err) }
    ur, err := measured.ReactionsU()
    if err != nil { panic(err) }
    ua, err := measured.AtU(beams.Exact(1.0), beams.Exact(2.0), beams.Exact(3.0))
    if err != nil { panic(err) }
    if ur.ForceA.Err != nil || ua.Moment.Err != nil { panic("unavailable") }
    fmt.Printf("uncertain %.3f +/- %.3f; %.3f +/- %.3f\n",
        ur.ForceA.Value, ur.ForceA.StdDev, ua.Moment.Value, ua.Moment.StdDev)
}
```

```text
plain 4.000 4.000
uncertain 4.000 +/- 0.200; 4.000 +/- 0.200
```

### JavaScript and TypeScript

Inputs count as independent in this example and in this binding.

<!-- run: javascript -->
```js
import { readFileSync } from 'node:fs';
import { load } from './wasm/js/beams.js';
const { f64: beams } = await load(readFileSync('target/wasm/ricemath_beams_wasm.wasm'));
// Plain.
const r = beams.reactions('simple_point', [4, 2, 8]);
const a = beams.at('simple_point', [4, 2, 8], 1, 2, 3);
console.log(`plain ${r.forceA.toFixed(3)} ${a.moment.toFixed(3)}`);
// Uncertain. Inputs count as independent.
const beam = [4, 2, { value: 8, stdDev: 0.4 }];
const ur = beams.reactions('simple_point', beam).forceA;
const ua = beams.at('simple_point', beam, 1, 2, 3).moment;
console.log(`uncertain ${ur.value.toFixed(3)} +/- ${ur.stdDev.toFixed(3)}; ${ua.value.toFixed(3)} +/- ${ua.stdDev.toFixed(3)}`);
```

```text
plain 4.000 4.000
uncertain 4.000 +/- 0.200; 4.000 +/- 0.200
```

### Perl

Inputs count as independent in this example and in this binding.

<!-- run: perl -->
```perl
use strict;
use warnings;
use Math::RiceMath::Beams qw(reactions at);
# Plain.
my $beam = { kind => 0, args => [4, 2, 8] };
my $r = reactions($beam);
my $a = at($beam, 1, 2, 3);
printf "plain %.3f %.3f\n", $r->{force_a}, $a->{moment};
# Uncertain. Inputs count as independent.
my $measured = { kind => 0, args => [4, 2, { value => 8, std_dev => 0.4 }] };
my $ur = reactions($measured)->{force_a};
my $ua = at($measured, 1, 2, 3)->{moment};
printf "uncertain %.3f +/- %.3f; %.3f +/- %.3f\n",
    $ur->{value}, $ur->{std_dev}, $ua->{value}, $ua->{std_dev};
```

```text
plain 4.000 4.000
uncertain 4.000 +/- 0.200; 4.000 +/- 0.200
```

### Matlab

Inputs count as independent in this example and in this binding.

<!-- run: matlab -->
```matlab
% Plain. Kind 0 is a simple beam with a point load.
beam = [0 4 2 8 0];
r = ricemath.beams.reactions(beam);
a = ricemath.beams.at(beam, 1, 2, 3);
fprintf('plain %.3f %.3f\n', r.force_a, a.moment);
% Uncertain. Inputs count as independent.
beam = struct('value', [0 4 2 8 0], 'std_dev', [0 0 0 0.4 0]);
ur = ricemath.beams.reactions(beam);
ua = ricemath.beams.at(beam, 1, 2, 3);
fprintf('uncertain %.3f +/- %.3f; %.3f +/- %.3f\n', ...
    ur.force_a.value, ur.force_a.std_dev, ua.moment.value, ua.moment.std_dev);
```

```text
plain 4.000 4.000
uncertain 4.000 +/- 0.200; 4.000 +/- 0.200
```

### Java

<!-- run: java -->
```java
import com.ricemath.beams.Beams;
import com.ricemath.beams.Measured;
public class GuideExample {
    public static void main(String[] args) {
        // Plain.
        var beam = new Beams.Beam(0, 4, 2, 8, 0);
        var r = Beams.reactions(beam);
        var a = Beams.at(beam, 1, 2, 3);
        System.out.printf("plain %.3f %.3f%n", r.forceA(), a.moment());
        // Uncertain.
        var measured = new Beams.MeasuredBeam(0, Measured.exact(4), Measured.exact(2),
            new Measured(8, 0.4), Measured.exact(0));
        var ur = Beams.reactions(measured).forceA();
        var ua = Beams.at(measured, Measured.exact(1), Measured.exact(2), Measured.exact(3)).moment();
        System.out.printf("uncertain %.3f +/- %.3f; %.3f +/- %.3f%n",
            ur.value(), ur.stdDev(), ua.value(), ua.stdDev());
    }
}
```

```text
plain 4.000 4.000
uncertain 4.000 +/- 0.200; 4.000 +/- 0.200
```

### C#

<!-- run: csharp -->
```csharp
using RiceMath.Beams;

// Plain.
var beam = new Beam(BeamKind.SimplePoint, 4, 2, 8, 0);
var r = BeamMath.Reactions(beam);
var a = BeamMath.At(beam, 1, 2, 3);
Console.WriteLine(FormattableString.Invariant($"plain {r.ForceA:F3} {a.Moment:F3}"));
// Uncertain.
var measured = new MeasuredBeam(BeamKind.SimplePoint, Measured.Exact(4), Measured.Exact(2), new Measured(8, 0.4));
var ur = BeamMath.Reactions(measured).ForceA;
var ua = BeamMath.At(measured, Measured.Exact(1), Measured.Exact(2), Measured.Exact(3)).Moment;
Console.WriteLine(FormattableString.Invariant($"uncertain {ur.Value:F3} +/- {ur.StdDev:F3}; {ua.Value:F3} +/- {ua.StdDev:F3}"));
```

```text
plain 4.000 4.000
uncertain 4.000 +/- 0.200; 4.000 +/- 0.200
```

### Python

Python currently exposes four measured influence calls and measured `search_extremes`.
It has no public `reactions` or `at` call. Use the reaction and moment influence
ordinates for this point-load example. Here the position is measured (2 m with
standard deviation 0.01 m), and the force is exact.

This example supplies a small one-source number. Your measurement package can supply the same arithmetic protocol and retain shared sources.

<!-- run: python -->
```python
import pyrmathbeams as beams

# Plain.
r = 8.0 * beams.influence_reaction_a(4.0, 2.0)
a = 8.0 * beams.influence_moment(4.0, 1.0, 2.0)
print(f"plain {r:.3f} {a:.3f}")

# A small one-source number for this example. For several measured inputs,
# use your measurement package's arithmetic and covariance operation.
class Measurement:
    def __init__(self, nominal, std_dev=0):
        self.nominal, self.coefficient = nominal, std_dev
    @property
    def std_dev(self):
        return abs(self.coefficient)
    def __sub__(self, value):
        return Measurement(self.nominal - value, self.coefficient)
    def __mul__(self, value):
        return Measurement(self.nominal * value, self.coefficient * value)
    __rmul__ = __mul__
    def __radd__(self, value):
        return Measurement(value + self.nominal, self.coefficient)

# Uncertain: replace the load position. The 8 kN force is exact here.
position = Measurement(2.0, 0.01)
ur = 8.0 * beams.influence_reaction_a(4.0, position)
ua = 8.0 * beams.influence_moment(4.0, 1.0, position)
print(f"uncertain {ur.nominal:.3f} +/- {ur.std_dev:.3f}; {ua.nominal:.3f} +/- {ua.std_dev:.3f}")
```

```text
plain 4.000 4.000
uncertain 4.000 +/- 0.020; 4.000 +/- 0.020
```

### R

This example supplies a small one-source number. Your measurement package can supply the same arithmetic protocol and retain shared sources.

<!-- run: r -->
```r
library(ricemathbeams)
# Plain.
beam <- simple_point(4, 2, 8)
r <- reactions(beam)
a <- at(beam, 1, 2, 3)
cat(sprintf("plain %.3f %.3f\n", r[["force_a"]], a[["moment"]]))
# A one-source number for this example. Use your measurement package for
# several measured inputs and their covariance.
measurement <- function(nominal, coefficient = 0) {
  structure(list(nominal = nominal, std_dev = abs(coefficient), coefficient = coefficient),
            class = "uncertain")
}
Ops.uncertain <- function(e1, e2) {
  if (!inherits(e1, "uncertain")) e1 <- measurement(e1)
  if (!inherits(e2, "uncertain")) e2 <- measurement(e2)
  switch(.Generic,
    "+" = measurement(e1$nominal + e2$nominal, e1$coefficient + e2$coefficient),
    "-" = measurement(e1$nominal - e2$nominal, e1$coefficient - e2$coefficient),
    "*" = measurement(e1$nominal * e2$nominal,
                      e1$nominal * e2$coefficient + e2$nominal * e1$coefficient))
}
registerS3method("Ops", "uncertain", Ops.uncertain)
# Uncertain.
beam <- simple_point(4, 2, measurement(8, 0.4))
ur <- reactions(beam)$force_a
ua <- at(beam, 1, 2, 3)$moment
cat(sprintf("uncertain %.3f +/- %.3f; %.3f +/- %.3f\n",
    ur$nominal, ur$std_dev, ua$nominal, ua$std_dev))
```

```text
plain 4.000 4.000
uncertain 4.000 +/- 0.200; 4.000 +/- 0.200
```

### Fortran

<!-- run: fortran -->
```fortran
program guide_example
  use ricemath_beams
  implicit none
  type(rm_beams_beam) :: beam
  type(rm_beams_reactions_t) :: r
  type(rm_beams_response) :: a
  type(measured_beam) :: measured_input
  type(uncertain_reactions) :: ur
  type(uncertain_at) :: ua
  type(rm_beams_error_detail) :: detail
  integer(c_int32_t) :: status
  ! Plain.
  beam = rm_beams_beam(0, [4d0, 2d0, 8d0, 0d0])
  status = rm_beams_reactions(beam, r, detail)
  if (status /= 0) stop 1
  status = rm_beams_at(beam, 1d0, 2d0, 3d0, a, detail)
  if (status /= 0) stop 1
  write(*,'(a,f5.3,1x,f5.3)') 'plain ', r%force_a, a%moment
  ! Uncertain.
  measured_input = measured_beam(0, [measured(4d0,0d0), measured(2d0,0d0), &
                                    measured(8d0,0.4d0), measured(0d0,0d0)])
  status = rm_beams_reactions(measured_input, ur, detail)
  if (status /= 0) stop 1
  status = rm_beams_at(measured_input, measured(1d0,0d0), measured(2d0,0d0), &
                      measured(3d0,0d0), ua, detail)
  if (status /= 0) stop 1
  write(*,'(a,f5.3,a,f5.3,a,f5.3,a,f5.3)') 'uncertain ', &
    ur%force_a%value, ' +/- ', ur%force_a%std_dev, '; ', ua%moment%value, ' +/- ', ua%moment%std_dev
end program
```

```text
plain 4.000 4.000
uncertain 4.000 +/- 0.200; 4.000 +/- 0.200
```

### Ada

Ada has measured overloads for the six influence calls. Its beam calls take plain numbers only. This example therefore compares influence reactions. Measured calls need the C
library; on Linux link it with `-Wl,--no-as-needed -lricemath_beams_capi`.

<!-- run: ada -->
```ada
with Ada.Text_IO; use Ada.Text_IO;
with Ricemath_Beams.Influence;
procedure Guide_Example is
   package B is new Ricemath_Beams.Influence (Long_Float);
   package IO is new Ada.Text_IO.Float_IO (Long_Float);
   Plain : B.Result;
   Result : B.Uncertain_Result;
begin
   -- Plain: unit-load reaction at A.
   Plain := B.Influence_Reaction_A (4.0, 2.0);
   if not Plain.Success then raise Program_Error; end if;
   Put ("plain "); IO.Put (Plain.Value, Fore => 1, Aft => 3, Exp => 0); New_Line;
   -- Uncertain. Ada currently has measured influence calls, not measured beams.
   Result := B.Influence_Reaction_A ((4.0, 0.0), (2.0, 0.01));
   if not Result.Success then raise Program_Error; end if;
   Put ("uncertain "); IO.Put (B.Value (Result), Fore => 1, Aft => 4, Exp => 0);
   Put (" +/- "); IO.Put (Result.Std_Dev, Fore => 1, Aft => 4, Exp => 0); New_Line;
end Guide_Example;
```

```text
plain 0.500
uncertain 0.5000 +/- 0.0025
```

### COBOL

<!-- run: cobol -->
```cobol
       >>source format free
identification division.
program-id. guide-example.
data division.
working-storage section.
copy "rm-types.cpy".
copy "rm-uncertain.cpy".
01 plain-x usage comp-2 value 1.
01 plain-e usage comp-2 value 2.
01 plain-i usage comp-2 value 3.
01 result-value pic 9.999.
01 result-std pic 9.999.
procedure division.
    *> Plain: reactions and at of a simple point load.
    move 0 to beam-kind
    move 4 to beam-arg(1)
    move 2 to beam-arg(2)
    move 8 to beam-arg(3)
    call static "rm_beams_reactions" using by reference rm-beams-beam
        rm-beams-reactions rm-beams-error-detail returning rm-status-u end-call
    if rm-status-u not = 0 move 1 to return-code stop run end-if
    compute result-value rounded = react-force-a
        on size error move 1 to return-code stop run end-compute
    display "plain reaction " result-value end-display
    call static "rm_beams_at" using by reference rm-beams-beam
        by value plain-x plain-e plain-i
        by reference rm-beams-response rm-beams-error-detail
        returning rm-status-u end-call
    if rm-status-u not = 0 move 1 to return-code stop run end-if
    compute result-value rounded = resp-moment
        on size error move 1 to return-code stop run end-compute
    display "plain moment " result-value end-display
    *> Uncertain: constructor values followed by x, e, i.
    initialize rm-inputs-u rm-deviations-u
    move 0 to rm-kind-u
    move 4 to rm-value-u(1)
    move 2 to rm-value-u(2) rm-value-u(5)
    move 8 to rm-value-u(3)
    move 1 to rm-value-u(4)
    move 3 to rm-value-u(6)
    move 0.4 to rm-std-dev-u(3)
    perform rm-beams-reactions-u
    if rm-status-u not = 0 move 1 to return-code stop run end-if
    compute result-value rounded = rm-out-value-u(1)
        on size error move 1 to return-code stop run end-compute
    compute result-std rounded = rm-out-std-dev-u(1)
        on size error move 1 to return-code stop run end-compute
    display "uncertain reaction " result-value " +/- " result-std end-display
    perform rm-beams-at-u
    if rm-status-u not = 0 move 1 to return-code stop run end-if
    compute result-value rounded = rm-out-value-u(2)
        on size error move 1 to return-code stop run end-compute
    compute result-std rounded = rm-out-std-dev-u(2)
        on size error move 1 to return-code stop run end-compute
    display "uncertain moment " result-value " +/- " result-std end-display
    goback.
copy "rm-uncertain-calls.cpy".
```

```text
plain reaction 4.000
plain moment 4.000
uncertain reaction 4.000 +/- 0.200
uncertain moment 4.000 +/- 0.200
```

## Warnings, corners and unavailable outputs

`near_limit` means an input value plus or minus two standard deviations leaves
its allowed range, or reaches a corner of a formula. The full result is returned
with a warning that names the input. A nominal value outside its range is still
an error, just as in a plain call. For example, a load position of 0.01 with
standard deviation 0.01 on a 4 m beam warns about `load_x`.

| Language | How to see a warning | How an unavailable output appears |
|---|---|---|
| Rust | Print the result: `near_limit: load_x`; inspect `warning` | An output is `Err(Unavailable::Jump { .. })`; a scalar returns an error |
| C | Read each `note`, even with status 0; `rm_beams_note_text(note)` gives `near_limit`; the encoded input position names `load_x` | Note kind 2, value and standard deviation NaN |
| Go | Display `Warning.String()`: `near_limit: load_x` | Field `Err` gives the reason; a scalar returns an error |
| Python | `NearLimitWarning: near_limit: load_x` | `None` and an `unavailable` reason map |
| R | Warning of class `near_limit`: `near_limit: load_x` | `NA_real_` and an `unavailable` reason list |
| JavaScript | `console.warn` and `warnings`: `near_limit: load_x` | `null` and an `unavailable` reason map |
| Perl | `carp` prints `near_limit` with the input name | `undef` and an `unavailable` reason hash |
| MATLAB / Octave | Warning id `ricemath:beams:near_limit`, with the input name | NaN and an `unavailable` reason struct |
| Java | `warnings()` and a `System.Logger` WARNING name the input | `isAvailable()` is false; reading the value throws with its reason |
| C# | `Warnings` and `ToString()` name the input | `IsAvailable` is false; reading `Value` throws `BeamsException` with its reason |
| Ada | Check `Success`, then display `Image(Result)`; `Note_Input` names the input | Failed scalar result; check `Fault` before `Value` |
| Fortran | Check status, then `note` and `input_name` on every field | Note kind 2; do not use that field's value |
| COBOL | Check status, then each `rm-note-u`; `rm-beams-note-text-u` gives the text | Note kind 2; do not use that output slot |

Near a corner the library gives the larger plus or minus. It uses a complete
gradient from one side, including linked inputs, rather than mixing slopes.
It compares all nearby combinations of sides. Let s be the step across a formula
seam, calculated at run time, and u the largest standard deviation from those
sides. For a corner (s at most 0.01 u), it reports u + s and scales that side's
gradient to agree. It also gives the `near_limit` warning.

For a larger step the output is unavailable, with a reason. For example,
`at` at x = 2 for the point-load beam, with load position 2 and standard deviation
0.01, cannot give a shear plus or minus across the force jump. Moment, slope
and deflection can still be available. Check each output before using it.
Choose a section farther from the jump, reduce the position uncertainty with
a better measurement, or analyze both sides separately. Do not replace the
unavailable value with zero. A scalar call, or a call with no output left,
returns an error.

## Correlated inputs

Inputs are independent when no correlation is given. With linked inputs use
variance = sum over i and j of g[i] g[j] u[i] u[j] r[i][j]. Here g is the full
gradient in plain input order, u the input standard deviations, and r the
correlation matrix. The output standard deviation is the square root of variance.
The matrix must be finite, symmetric, positive semidefinite, have ones on its
diagonal and entries between minus one and one. An identity matrix means
independent inputs.

Rust has `*_propagate`; C has `_propagate`; Go has `Propagate` functions.
Java has `influencePropagate`, `reactionsPropagate`, `atPropagate` and
`extremesPropagate`. C# has `ReactionsPropagate`, `AtPropagate`, `ExtremesPropagate` and
one `Propagate` method for each influence function. Ada influence overloads and Fortran measured calls accept a
correlation matrix. COBOL uses `rm-corr-u` and `rm-corr-pointer-u`.
Python and R keep the caller's arithmetic and covariance across calls.
For example, subtracting two results made from the same measured position must
keep that shared source; treating them as independent gives the wrong spread.

JavaScript, Perl and MATLAB count inputs as independent. For linked inputs use
the returned full gradient and your covariance matrix to calculate variance.
Do not pass an opaque uncertain handle as a plain number. At a corner, linked
inputs require comparing the full gradients of all sides with that covariance;
use a correlation-aware binding for that case.

## Where it applies

The [function reference](../pages/functions.md) names the measured form and current
availability for all 17 single-load beam kinds and all six influence functions.
Ten beam kinds currently have measured reactions and `at`; nine have measured
extremes. Ada currently has the six measured influence calls only. Python currently has
four measured influence calls and measured search, but no beam response calls. Java includes
measured overloads for double precision; float calls take plain numbers. C# is the same as Java.
Superposition, continuous beams, moving loads, stiffness and batch calls take
plain numbers only. Excel's six influence functions have `_U` forms with value
and standard deviation cells; see the [Excel page](../excel.md).

This is a first-order method: it propagates local partial derivatives. It does
not replace a nonlinear probability calculation or a safety check. Large input
spread can make a local approximation poor, even when no warning is returned.
