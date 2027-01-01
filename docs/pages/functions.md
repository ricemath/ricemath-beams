# ricemath-beams

**Languages:** [Rust](https://github.com/ricemath/ricemath-beams/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-beams/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-beams/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-beams/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-beams/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-beams/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-beams/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-beams/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-beams/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-beams/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-beams/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-beams/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-beams/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-beams/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-beams/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-beams/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-beams/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-beams/blob/main/cobol/README.md)

## In plain words

This library works out how a [beam](https://en.wikipedia.org/wiki/Beam_(structure)) bends and what its <abbr title="a place that holds the beam up">supports</abbr> carry. You give it the length, the supports and the [loads](https://en.wikipedia.org/wiki/Structural_load), and it gives back forces, [bending moments](https://en.wikipedia.org/wiki/Bending_moment) and [deflections](https://en.wikipedia.org/wiki/Deflection_(engineering)).

**What you can do with it:**
- Find the force that each support carries when one weight sits on a beam: [SimplePoint](#simplepoint), then [reactions](#reactions).
- Find the support forces when a load is spread along the beam, as for a floor joist: [SimpleUniform](#simpleuniform), [SimplePartialUniform](#simplepartialuniform) and [SimpleTriangular](#simpletriangular).
- Check a shelf, a balcony or a lever that is held at one end only (a [cantilever](https://en.wikipedia.org/wiki/Cantilever)): [CantileverPoint](#cantileverpoint), [CantileverUniform](#cantileveruniform) and [CantileverTriangular](#cantilevertriangular).
- Read the [shear force](https://en.wikipedia.org/wiki/Shear_force), the bending moment, the slope and the deflection at any place of the beam: [at](#at).
- Find the largest bending moment and the largest sag, and where they are: [extremes](#extremes) and [search_extremes](#search_extremes).
- Add up many loads on one beam: [LoadedBeam](#loadedbeam).
- Find the worst bending moment that a truck can cause on a bridge: [moving_max_moment](#moving_max_moment), which builds on [influence_moment](#influence_moment).
- Work out a beam that lies over three or more supports: [continuous_span_ends](#continuous_span_ends) and [continuous_at](#continuous_at).

**Who uses it:**
- Structural engineers, who check that a [joist](https://en.wikipedia.org/wiki/Joist) or a [lintel](https://en.wikipedia.org/wiki/Lintel) does not bend too far under its load.
- Bridge engineers, who look for the worst bending moment that a train of wheel loads causes.
- Mechanical designers, who size a bracket, a lever or a short shaft as a cantilever.
- Students and teachers of [statics](https://en.wikipedia.org/wiki/Statics), who check hand calculations.
- Software developers, who build design tools and want exact textbook formulas in a small library that needs no memory allocation and no dependency except `libm`.

**Main topics:**
- [Beam](https://en.wikipedia.org/wiki/Beam_(structure)): a long bar that carries load across a gap. The library covers five ways to hold it: two simple supports, a cantilever, both ends fixed, a propped cantilever and an overhang.
- [Euler–Bernoulli beam theory](https://en.wikipedia.org/wiki/Euler%E2%80%93Bernoulli_beam_theory): the model of the library. The bends are small and the stiffness is the same along the beam.
- [Shear force](https://en.wikipedia.org/wiki/Shear_force) and [bending moment](https://en.wikipedia.org/wiki/Bending_moment): the forces inside the beam that a load causes.
- [Deflection](https://en.wikipedia.org/wiki/Deflection_(engineering)): how far the beam moves from its straight line, and how it tilts (the slope, in [radians](https://en.wikipedia.org/wiki/Radian)).
- [Second moment of area](https://en.wikipedia.org/wiki/Second_moment_of_area) and [Young's modulus](https://en.wikipedia.org/wiki/Young%27s_modulus): how stiff the shape and the material are. The library asks for both, as `i` and `e`.
- [Structural load](https://en.wikipedia.org/wiki/Structural_load): a point force, an even load, a triangular load or a [couple](https://en.wikipedia.org/wiki/Couple_(mechanics)).
- [Superposition principle](https://en.wikipedia.org/wiki/Superposition_principle): the effect of all loads is the sum of the effects of each load.
- [Statically indeterminate](https://en.wikipedia.org/wiki/Statically_indeterminate) beams: fixed, propped and continuous beams need the bending of the beam, not only static balance. For a continuous beam, the library uses the [three-moment equation](https://en.wikipedia.org/wiki/Theorem_of_three_moments).
- [Influence line](https://en.wikipedia.org/wiki/Influence_line): what one unit force does at one place when it stands at each position. A train of [axles](https://en.wikipedia.org/wiki/Axle) uses it.

**A small example.** A beam of 4 m on two supports carries 10 kN in the middle. Each support carries 5 kN, and the bending moment in the middle is 10 kN m. A kilonewton ([kN](https://en.wikipedia.org/wiki/Newton_(unit))) is a force of about 100 kilograms of weight ([kilogram-force](https://en.wikipedia.org/wiki/Kilogram-force)).

```rust
use ricemath_beams::{Beam, SimplePoint};
let beam = SimplePoint::new(4.0_f64, 2.0, 10.0).unwrap(); // span 4, force 10 at 2
let r = beam.reactions().unwrap();
assert_eq!((r.force_a, r.force_b), (5.0, 5.0)); // each support carries 5
assert_eq!(beam.at(2.0, 1.0, 1.0).unwrap().moment, 10.0); // moment in the middle
```

![Five ways to hold a beam: two simple supports, a cantilever, fixed at both ends, a propped cantilever and an overhang, each with one load arrow](../images/beam-support-types.svg)

Number types: each function `name` takes `f64`. Its form `name_f32` takes `f32` and rounds the result one time. A function that takes measured numbers has `name_u`. Its form `name_ratio` takes integers and exact ratios. For example, `influence_reaction_a(4.0, 1.0)` gives `0.75`, `influence_reaction_a_f32(4.0, 1.0)` gives `0.75`, and `influence_reaction_a_ratio(4, (1, 3))` gives `0.9166666666666666`, the rounded value of the exact ratio 11/12.

A ratio result is exact only when the function has a formula that uses only `+`, `-`, `*`, `/` and whole powers; the form then gives an exact `Fraction`. Otherwise the result is rounded to `f64` one time. A 64-bit integer that `f64` cannot hold is an error, not a rounded value. The file `docs/number-forms.tsv` has the list of the number forms of every function.

## Words to know

- **[Beam](https://en.wikipedia.org/wiki/Beam_(structure))**: a long bar that carries weight across a gap.
- **[Span](https://en.wikipedia.org/wiki/Span_(engineering))**: the distance between two supports.
- **Support**: a place that holds the beam up. A simple support lets the beam turn. A fixed support holds the beam firmly and stops it from turning.
- **[Cantilever](https://en.wikipedia.org/wiki/Cantilever)**: a beam that is held at one end only. The other end is free.
- **Propped cantilever**: a beam that is fixed at one end and rests on a simple support at the other end.
- **Overhang**: the part of a beam that reaches past a support.
- **Continuous beam**: one beam that lies over three or more supports.
- **[Force](https://en.wikipedia.org/wiki/Force)**: a push or a pull. A weight is a force that pulls down. Down is positive in this library.
- **[Kilonewton](https://en.wikipedia.org/wiki/Newton_(unit)) (kN)**: a unit of force. One kilonewton is about the weight of 100 kilograms.
- **Point force**: a force that acts at one place. See [structural load](https://en.wikipedia.org/wiki/Structural_load).
- **Even (uniform) load**: a load that is spread equally along the beam. It is given as force for each unit of length. See [structural load](https://en.wikipedia.org/wiki/Structural_load).
- **[Couple](https://en.wikipedia.org/wiki/Couple_(mechanics))**: a pure twist at one place. It is given as force times length. Clockwise is positive.
- **Reaction**: the force with which a support pushes back on the beam.
- **[Shear](https://en.wikipedia.org/wiki/Shear_force)**: the sideways cutting force inside the beam at one place.
- **[Bending moment](https://en.wikipedia.org/wiki/Bending_moment)**: how hard the load tries to bend the beam at one place. It is positive when the beam sags (the middle goes down).
- **Slope**: how much the beam is tilted at one place, in [radians](https://en.wikipedia.org/wiki/Radian).
- **[Deflection](https://en.wikipedia.org/wiki/Deflection_(engineering))**: how far the beam moves from its straight line. It is negative when the beam bends down.
- **[Modulus of elasticity](https://en.wikipedia.org/wiki/Young%27s_modulus) (`e`)**: how stiff the material is. Steel is stiffer than wood.
- **[Second moment of area](https://en.wikipedia.org/wiki/Second_moment_of_area) (`i`)**: how stiff the shape of the cross section is. A tall beam is stiffer than a flat one.
- **[Influence line](https://en.wikipedia.org/wiki/Influence_line)**: a graph that shows what one unit weight does at one place when it stands at each position of the beam.
- **[Axle](https://en.wikipedia.org/wiki/Axle) train**: a row of wheel loads, like a truck, that drives over the beam.
- **[Superposition](https://en.wikipedia.org/wiki/Superposition_principle)**: adding the effects of single loads to get the effect of all loads.
- **[Statically indeterminate](https://en.wikipedia.org/wiki/Statically_indeterminate)**: a beam whose support forces need the bending of the beam, not only static balance. Fixed, propped and continuous beams are of this kind.
- **[Units](https://en.wikipedia.org/wiki/Unit_of_measurement)**: the library has no units. Use one set of units for all inputs. Metres and kilonewtons are a good choice.
- **Result type**: every function that can fail gives back either a value or an `Error`. The error names the input that is wrong.

![The sign rules: x runs from the left end, a downward load is positive, a support force that pushes up is positive, a sagging moment is positive, a clockwise couple is positive and an upward deflection is positive](../images/sign-rules.svg)

## How the parts fit together

The usual order of calls is: choose a beam type, read its results, and search for peaks only when the type has no exact form.

- **Make a beam.** Pick the type that matches the supports and the load.
  - Two simple supports: [SimplePoint](#simplepoint), [SimpleUniform](#simpleuniform), [SimplePartialUniform](#simplepartialuniform), [SimpleTriangular](#simpletriangular), [SimpleCouple](#simplecouple), [SimpleEndMoments](#simpleendmoments).
  - Fixed at one end only: [CantileverPoint](#cantileverpoint), [CantileverUniform](#cantileveruniform), [CantileverEndCouple](#cantileverendcouple), [CantileverPartialUniform](#cantileverpartialuniform), [CantileverTriangular](#cantilevertriangular).
  - Fixed or propped ends: [FixedPoint](#fixedpoint), [FixedUniform](#fixeduniform), [ProppedPoint](#proppedpoint), [ProppedUniform](#proppeduniform).
  - Reaching past a support: [OverhangPoint](#overhangpoint), [OverhangUniform](#overhanguniform).
  - Several loads, or a load that no type above covers: [LoadedBeam](#loadedbeam). Use it instead of the single-load types.
- **Read the beam.** Every type has the same readers: [length](#length), [reactions](#reactions), [at](#at) (one place) and [extremes](#extremes) (the peaks, only for types with an exact form).
- **Find the peaks.** If a type has no `extremes`, use [search_extremes](#search_extremes). Use it instead of `extremes`, and give the position of every couple.
- **Influence lines and moving loads (simple span).** [influence_reaction_a](#influence_reaction_a), [influence_reaction_b](#influence_reaction_b), [influence_shear](#influence_shear) and [influence_moment](#influence_moment) answer for one unit force. [moving_max_moment_at](#moving_max_moment_at) and [moving_max_moment](#moving_max_moment) do the same for a whole train of axles.
- **Many influence values at once (Rust).** The four `_batch` functions, from [influence_reaction_a_batch](#influence_reaction_a_batch) to [influence_moment_batch](#influence_moment_batch), give the same results as the scalar calls. [BatchError](#batcherror) reports a wrong slice length, and [batch_kernel](#batch_kernel) names the code that runs them.
- **Beams over three or more supports.** Call [continuous_span_ends](#continuous_span_ends) for the support values, then [continuous_at](#continuous_at) for one place inside a span.

![A map of the function groups: make a beam, read it, search for peaks; influence lines and moving loads; batch calls; continuous beams](../images/call-map.svg)

The names below are the Rust names of the crate root. The other language pages use the same words for the same functions.

## Input numbers

### ExactNumber

**In plain words:** Answers: which numbers may I give to a `_ratio` function? Whole numbers of 32 and 64 bits, exact ratios ([Fraction](#fraction)) and pairs of whole numbers `(numerator, denominator)` all work, and one call can mix them.

**More detail:** A whole number that `f64` cannot hold exactly, such as `2^53 + 1`, is refused and is not rounded. A ratio is rounded to `f64` one time only, at the end. A number above 2147483647 needs its type, for example `4_000_000_000_000_i64`.

**How it fits:** Pass the numbers straight to a `_ratio` function. Use [Fraction](#fraction) when you already hold an exact ratio.

**Inputs:** Each number has a type of its own. A pair with the denominator 0 is refused.

**Result:** The exact value as a [Fraction](#fraction), or the `f64` of the number.

**It fails when:** An integer is not exact in `f64`, or a pair has the denominator 0. The error names the input.

**Method:** Exact integer arithmetic on a ratio of 128-bit integers, then one rounding to `f64`.

### Fraction

**In plain words:** Answers: how do I keep an exact ratio, such as one third, without rounding it? A `Fraction` holds a numerator and a denominator.

**More detail:** A `Fraction` is equal to a pair `(numerator, denominator)` when both have the same value: `(1, 3)` and the `Fraction` 1/3 are equal. Sums, differences, products and quotients are exact, and a result that does not fit in 128 bits gives no value.

**How it fits:** Make one with `Fraction::new`, then pass it to a `_ratio` function. It is also an input of [ExactNumber](#exactnumber).

**Inputs:** A numerator and a denominator of 128-bit integers. A denominator of 0 gives no value.

**Result:** An exact ratio, or no value when a calculation does not fit.

**It fails when:** The denominator is 0 or a calculation is outside 128 bits.

**Method:** Exact integer arithmetic on numerator and denominator, reduced to lowest terms.

## Beams on two simple supports

### SimplePoint

**In plain words:** Answers: what happens in a beam that rests on two supports, with one heavy weight on it? Use it for a plank on two blocks with one load.

**More detail:** The weight splits between the two supports by lever arm: the support that is nearer to the force carries more. With the force at the distance `a` from the left end, the left support carries `p (span - a) / span` and the right support carries `p a / span`. The largest [bending moment](https://en.wikipedia.org/wiki/Bending_moment) is `p a (span - a) / span`, and it lies under the force. The model is an [Euler–Bernoulli beam](https://en.wikipedia.org/wiki/Euler%E2%80%93Bernoulli_beam_theory) with a constant stiffness `e i`. In the crate's example, a force of 10 in the middle of a span of 4 gives 5 at each support and a moment of 10 at the middle.

**How it fits:** Make the beam with `SimplePoint`, then call [reactions](#reactions), [at](#at) or [extremes](#extremes) on it. For a load that covers a length, use [SimpleUniform](#simpleuniform) or [SimplePartialUniform](#simplepartialuniform). For several loads together, use [LoadedBeam](#loadedbeam).

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a`: where the force acts. Measured from the left end. From 0 up to the span (or length), finite.
- `p`: the force, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `span` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a simply supported beam with one point force.

**Uncertainty:** `SimplePoint::new_u`, then `reactions_u`, `at_u` and `extremes_u`; `near_limit` names lengths, positions, E or I within two standard deviations of a bound; `x = a` is a moment corner warning and a shear jump (shear unavailable); extreme-position branch changes can also make an output unavailable.

### SimpleUniform

**In plain words:** Answers: what happens in a beam on two supports when a load is spread evenly along its whole length? Use it for a floor joist that carries a floor.

**More detail:** The total load is `w` times `span`, and each support carries half of it. The largest [bending moment](https://en.wikipedia.org/wiki/Bending_moment) is `w span^2 / 8`, in the middle. The largest [deflection](https://en.wikipedia.org/wiki/Deflection_(engineering)) is `5 w span^4 / (384 e i)`, downward, also in the middle. In the crate's example, a span of 6 m with 10 kN/m gives 30 kN at each support, a moment of 45 kN m at 3 m and a deflection of about 10 mm downward (with `e` = 210e6 kN/m² and `i` = 8.0e-5 m⁴).

**How it fits:** Use [SimplePoint](#simplepoint) for one force, [SimplePartialUniform](#simplepartialuniform) when the load covers only a part, and [SimpleTriangular](#simpletriangular) when the load grows along the span. After you make the beam, read it with [reactions](#reactions), [at](#at) and [extremes](#extremes).

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a simply supported beam with an even load.

**Uncertainty:** `SimpleUniform::new_u`, then `reactions_u`, `at_u` and `extremes_u`; `near_limit` names lengths, positions, E or I within two standard deviations of a bound; continuous formula corners give a warning and the larger standard deviation; a branch step above 0.01 times that deviation makes the affected output unavailable (none in the smooth interior).

### SimplePartialUniform

**In plain words:** Answers: what happens in a beam on two supports when an even load covers only a part of it? Use it for a pile of bricks that lies on a part of a plank.

**More detail:** The loaded part carries the total force `w (a2 - a1)`. This force acts at the middle of the loaded part, so each support carries a share that depends on how far that middle point is from it. In the crate's example, 3 for each unit of length from 2 to 6 on a span of 8 gives a total of 12 that acts at 4, so each support carries 6. This type has no exact formula for its largest values: use [search_extremes](#search_extremes).

**How it fits:** Use [SimpleUniform](#simpleuniform) when the load covers the whole span, and [SimpleTriangular](#simpletriangular) for a load that grows in a straight line. Read the result with [reactions](#reactions) and [at](#at), and find the peaks with [search_extremes](#search_extremes).

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a1` and `a2`: where the load starts and ends, measured from the left end. They must satisfy 0 <= a1 < a2 <= span. Finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `span` is 0 or less, a position is outside the beam, or `a2` is not greater than `a1`. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a simply supported beam with an even load on a part of the span.

**Uncertainty:** Takes plain numbers only in this version; no uncertain reactions, `at` or extremes form is available.

### SimpleTriangular

**In plain words:** Answers: what happens in a beam on two supports when the load grows in a straight line from zero at the left support to a peak at the right support? Use it for water that pushes on a sloping beam.

**More detail:** The load is zero at the left support and grows in a straight line to `w` at the right support, so the total load is `w span / 2`. This total acts at two thirds of the span from the left. The left support carries one third of it (`w span / 6`) and the right support carries two thirds (`w span / 3`). The largest [bending moment](https://en.wikipedia.org/wiki/Bending_moment) is `w span^2 / (9 sqrt(3))`, at `x = span / sqrt(3)`. In the crate's example, a span of 6 with `w` = 3 gives 6 at the right support.

**How it fits:** Use [SimpleUniform](#simpleuniform) for a load that is the same everywhere, and [SimplePartialUniform](#simplepartialuniform) for a load on a part. Read the result with [reactions](#reactions), [at](#at) and [extremes](#extremes) (this type has an exact form).

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `w`: the load at the right support, in force per length. Positive means down. It is the peak, not the average and not the total. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a simply supported beam with a triangular load.

**Uncertainty:** `SimpleTriangular::new_u`, then `reactions_u`, `at_u` and `extremes_u`; `near_limit` names lengths, positions, E or I within two standard deviations of a bound; continuous formula corners give a warning and the larger standard deviation; a branch step above 0.01 times that deviation makes the affected output unavailable (none in the smooth interior).

### SimpleCouple

**In plain words:** Answers: what happens in a beam on two supports when a pure twist (a couple) acts at one point? Use it for a bracket that twists the beam.

**More detail:** A [couple](https://en.wikipedia.org/wiki/Couple_(mechanics)) is a pure twist, so it adds no net force. The two supports give equal and opposite forces of `m / span` that balance the twist. The bending moment jumps by `m` at the couple, and `at` gives the value on the right side of it. In the crate's example, a couple of 16 at the position 3 on a span of 8 gives a support force of 2 and a moment of 10 just right of the couple. This type has no exact formula for its largest values: use [search_extremes](#search_extremes) and give the position `a` in its `couples` list.

**How it fits:** Use [SimpleEndMoments](#simpleendmoments) when you know the bending moments at the ends instead of a twist inside the span. To combine a couple with other loads, use [LoadedBeam](#loadedbeam). Read the result with [reactions](#reactions) and [at](#at).

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a`: where the couple acts. Measured from the left end. From 0 up to the span (or length), finite.
- `m`: the couple, in force times length. Positive means clockwise. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `span` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a simply supported beam with one couple.

**Uncertainty:** Takes plain numbers only in this version; no uncertain reactions, `at` or extremes form is available.

### SimpleEndMoments

**In plain words:** Answers: what happens in a beam on two supports when the two ends are pushed by given bending moments and nothing else loads the beam? Use it when a joint at each end holds a known bending moment.

**More detail:** The [bending moment](https://en.wikipedia.org/wiki/Bending_moment) is a straight line from `ma` at the left end to `mb` at the right end. The [shear force](https://en.wikipedia.org/wiki/Shear_force) is the same everywhere and equals `(mb - ma) / span`. The two support forces are equal and opposite, so that they balance the end moments. In the crate's example, `ma` = -2 and `mb` = 6 on a span of 8 gives a force of 1 at the left support. This type has no exact formula for its largest values.

**How it fits:** One span of a continuous beam looks like this once its end moments are known: see [continuous_span_ends](#continuous_span_ends). For a twist inside the span, use [SimpleCouple](#simplecouple). Find the peaks with [search_extremes](#search_extremes).

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `ma` and `mb`: the bending moments at the left and right end, in force times length. Positive means the beam sags. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a simply supported beam with end moments.

**Uncertainty:** `SimpleEndMoments::new_u`, then `reactions_u`, `at_u`; extremes take plain numbers only; `near_limit` names lengths, positions, E or I within two standard deviations of a bound; there is no interior corner or jump, so no output is unavailable; end positions can still give a range warning.

## Cantilevers (fixed at one end, free at the other)

### CantileverPoint

**In plain words:** Answers: what happens in a beam that is built into a wall at one end, with one weight on it? Use it for a shelf bracket with one load.

**More detail:** The wall must hold the whole force and the twist that the force makes. The force at the wall equals `p`. The bending moment at the wall is `-p a`: the minus sign means that the top of the beam is stretched (a hogging moment). The largest moment is at the wall and the largest [deflection](https://en.wikipedia.org/wiki/Deflection_(engineering)) is at the free end. In the crate's example, a length of 4 with a force of 3 at the position 2 gives a force of 3 and a moment of -6 at the wall. The position `a` is measured from the wall.

**How it fits:** Use [CantileverUniform](#cantileveruniform) or [CantileverPartialUniform](#cantileverpartialuniform) for a load that covers a length. For a beam on two supports, use [SimplePoint](#simplepoint). Read the result with [reactions](#reactions), [at](#at) and [extremes](#extremes).

**Inputs:**
- `length`: length of the beam from the wall to the free end. Above 0, finite.
- `a`: where the force acts, measured from the wall (the fixed end). From 0 up to the length, finite.
- `p`: the force, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `length` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a cantilever with one point force.

**Uncertainty:** `CantileverPoint::new_u`, then `reactions_u`, `at_u` and `extremes_u`; `near_limit` names lengths, positions, E or I within two standard deviations of a bound; `x = a` is a moment corner warning and a shear jump (shear unavailable); extreme-position branch changes can also make an output unavailable.

### CantileverUniform

**In plain words:** Answers: what happens in a beam built into a wall when an even load covers its whole length? Use it for a balcony slab that carries its own weight.

**More detail:** The total load is `w length`, and the wall carries all of it. The moment at the wall is `-w length^2 / 2`. The largest [deflection](https://en.wikipedia.org/wiki/Deflection_(engineering)) is `-w length^4 / (8 e i)`, at the free end. In the crate's example, a length of 4 with `w` = 2 gives a moment of -16 at the wall.

**How it fits:** Use [CantileverPartialUniform](#cantileverpartialuniform) when the load covers only a part, [CantileverTriangular](#cantilevertriangular) when it falls to zero, and [CantileverPoint](#cantileverpoint) for one force. Read the result with [reactions](#reactions) and [extremes](#extremes).

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, or `length` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a cantilever with an even load.

**Uncertainty:** `CantileverUniform::new_u`, then `reactions_u`, `at_u` and `extremes_u`; `near_limit` names lengths, positions, E or I within two standard deviations of a bound; continuous formula corners give a warning and the larger standard deviation; a branch step above 0.01 times that deviation makes the affected output unavailable (none in the smooth interior).

### CantileverEndCouple

**In plain words:** Answers: what happens in a beam built into a wall when a twist (a couple) acts at the free end? Use it for a lever that you turn at its tip.

**More detail:** A [couple](https://en.wikipedia.org/wiki/Couple_(mechanics)) at the tip adds no force. The shear is zero, and the bending moment is the same everywhere: `-m`. So the beam bends with a constant curvature, and the largest [deflection](https://en.wikipedia.org/wiki/Deflection_(engineering)) is `-m length^2 / (2 e i)`, at the free end. In the crate's example, a length of 4 with `m` = 2 gives a moment of -2 everywhere and, for `e` = `i` = 1, a tip deflection of -16.

**How it fits:** Use [CantileverPoint](#cantileverpoint) for a force instead of a twist. To put a couple at another place, use [LoadedBeam](#loadedbeam). Read the result with [at](#at) and [extremes](#extremes).

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `m`: the couple at the free end, in force times length. Positive means clockwise. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, or `length` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a cantilever with an end couple.

**Uncertainty:** `CantileverEndCouple::new_u`, then `reactions_u`, `at_u` and `extremes_u`; `near_limit` names lengths, positions, E or I within two standard deviations of a bound; continuous formula corners give a warning and the larger standard deviation; a branch step above 0.01 times that deviation makes the affected output unavailable (none in the smooth interior).

### CantileverPartialUniform

**In plain words:** Answers: what happens in a beam built into a wall when an even load covers only a part of it? Use it for a shelf with books on the middle part.

**More detail:** The total load is `w (a2 - a1)`, and it acts at the middle of the loaded part. The force at the wall equals this total. The moment at the wall is the total times the distance from the wall to the middle of the load. The largest moment is at the wall and the largest [deflection](https://en.wikipedia.org/wiki/Deflection_(engineering)) is at the free end. In the crate's example, 3 for each unit of length from 2 to 6 on a length of 8 gives a force of 12 and a moment of -48 at the wall (12 times 4).

**How it fits:** Use [CantileverUniform](#cantileveruniform) when the load covers the whole length, and [LoadedBeam](#loadedbeam) for several loads. For a beam on two supports, use [SimplePartialUniform](#simplepartialuniform). Read the result with [reactions](#reactions) and [extremes](#extremes).

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `a1` and `a2`: where the load starts and ends, measured from the wall. They must satisfy 0 <= a1 < a2 <= length. `a2` is a position, not a width. Finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `length` is 0 or less, a position is outside the beam, or `a2` is not greater than `a1`. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a cantilever with an even load on a part of it.

**Uncertainty:** Takes plain numbers only in this version; no uncertain reactions, `at` or extremes form is available.

### CantileverTriangular

**In plain words:** Answers: what happens in a beam built into a wall when the load is largest at the wall and falls in a straight line to zero at the free end? Use it for loose soil that leans on a short wall.

**More detail:** The load is largest at the wall and falls in a straight line to zero at the free end, so the total load is `w length / 2`. The force at the wall equals this total. The moment at the wall is `-w length^2 / 6`, and the largest [deflection](https://en.wikipedia.org/wiki/Deflection_(engineering)) is `-w length^4 / (30 e i)` at the free end. In the crate's example, a length of 8 with `w` = 3 gives a force of 12 at the wall.

**How it fits:** Use [CantileverUniform](#cantileveruniform) for a load that is the same everywhere. A load that grows towards the free end is not this case: build it with [LoadedBeam](#loadedbeam). Read the result with [reactions](#reactions) and [extremes](#extremes).

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `w`: the load at the wall, in force per length. Positive means down. It is the peak, not the total. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, or `length` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a cantilever with a triangular load.

**Uncertainty:** `CantileverTriangular::new_u`, then `reactions_u`, `at_u` and `extremes_u`; `near_limit` names lengths, positions, E or I within two standard deviations of a bound; continuous formula corners give a warning and the larger standard deviation; a branch step above 0.01 times that deviation makes the affected output unavailable (none in the smooth interior).

## Beams with fixed or propped ends

### FixedPoint

**In plain words:** Answers: what happens in a beam that is held firmly at both ends, with one weight on it? Use it for a beam that is cast into two walls.

**More detail:** Both ends are held, so the beam cannot turn there. The beam is [statically indeterminate](https://en.wikipedia.org/wiki/Statically_indeterminate): the equations of static balance are not enough, so the bending of the beam supplies the missing equations. Each end takes a force and a holding moment. In the crate's example, a force of 8 in the middle of a span of 4 gives 4 at each end, a moment of -4 at the left end and a moment of +4 in the middle. Compared with simple supports, the fixed ends make the beam stiffer.

**How it fits:** Use [SimplePoint](#simplepoint) when the ends can turn, and [ProppedPoint](#proppedpoint) when only the left end is held. For several loads, use [LoadedBeam](#loadedbeam) with `Supports::FixedFixed`. Read the result with [reactions](#reactions), [at](#at) and [extremes](#extremes).

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a`: where the force acts. Measured from the left end. From 0 up to the span (or length), finite.
- `p`: the force, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `span` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a beam fixed at both ends with one point force.

**Uncertainty:** Takes plain numbers only in this version; no uncertain reactions, `at` or extremes form is available.

### FixedUniform

**In plain words:** Answers: what happens in a beam that is held firmly at both ends when an even load covers it? Use it for a slab that is cast into two walls.

**More detail:** Each end carries half of the total load, `w span / 2`. The [bending moment](https://en.wikipedia.org/wiki/Bending_moment) at each end is `-w span^2 / 12`. In the middle the moment has the other sign: `w span^2 / 24`. The largest [deflection](https://en.wikipedia.org/wiki/Deflection_(engineering)) is `-w span^4 / (384 e i)`, in the middle. In the crate's example, a span of 6 with `w` = 2 gives a force of 6 and a moment of -6 at each end.

**How it fits:** Use [SimpleUniform](#simpleuniform) when the ends can turn, and [ProppedUniform](#proppeduniform) when only the left end is held. Read the result with [reactions](#reactions), [at](#at) and [extremes](#extremes).

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a beam fixed at both ends with an even load.

**Uncertainty:** `FixedUniform::new_u`, then `reactions_u`, `at_u` and `extremes_u`; `near_limit` names lengths, positions, E or I within two standard deviations of a bound; continuous formula corners give a warning and the larger standard deviation; a branch step above 0.01 times that deviation makes the affected output unavailable (none in the smooth interior).

### ProppedPoint

**In plain words:** Answers: what happens in a beam that is built into a wall at the left and rests on a support at the right, with one weight on it? Use it for a beam with a post under its far end.

**More detail:** The left end is held firmly and the right end only rests on a support. The beam is [statically indeterminate](https://en.wikipedia.org/wiki/Statically_indeterminate), like one with two fixed ends. In the crate's example, a force of 10 in the middle of a span of 4 gives 6.875 at the fixed end, 3.125 at the right support and a holding moment of -7.5 at the fixed end. The moment in the middle is 6.25. This type has no exact formula for its largest values: use [search_extremes](#search_extremes).

**How it fits:** Use [ProppedUniform](#proppeduniform) for an even load, [FixedPoint](#fixedpoint) when both ends are held, and [SimplePoint](#simplepoint) when neither is. Read the result with [reactions](#reactions) and [at](#at).

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a`: where the force acts. Measured from the left end. From 0 up to the span (or length), finite.
- `p`: the force, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `span` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a propped cantilever with one point force.

**Uncertainty:** Takes plain numbers only in this version; no uncertain reactions, `at` or extremes form is available.

### ProppedUniform

**In plain words:** Answers: what happens in a beam that is built into a wall at the left and rests on a support at the right when an even load covers it? Use it for a floor beam with a post at one end.

**More detail:** The fixed end carries 5/8 of the total load `w span` and the simple support carries 3/8. The [bending moment](https://en.wikipedia.org/wiki/Bending_moment) at the fixed end is `-w span^2 / 8`. The largest [deflection](https://en.wikipedia.org/wiki/Deflection_(engineering)) is at `x = span (15 - sqrt(33)) / 16`, which is about 0.578 of the span from the fixed end. In the crate's example, a span of 4 with `w` = 2 gives 5 at the fixed end and a moment of -4 there.

**How it fits:** Use [ProppedPoint](#proppedpoint) for one force, [FixedUniform](#fixeduniform) when both ends are held, and [SimpleUniform](#simpleuniform) when neither is. Read the result with [reactions](#reactions), [at](#at) and [extremes](#extremes) (this type has an exact form).

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a propped cantilever with an even load.

**Uncertainty:** `ProppedUniform::new_u`, then `reactions_u`, `at_u` and `extremes_u`; `near_limit` names lengths, positions, E or I within two standard deviations of a bound; continuous formula corners give a warning and the larger standard deviation; a branch step above 0.01 times that deviation makes the affected output unavailable (none in the smooth interior).

## Beams that reach past a support

### OverhangPoint

**In plain words:** Answers: what happens in a beam that rests on two supports and reaches past the right one, with one weight at the tip? Use it for a diving board with a person at the end.

**More detail:** The beam rests on two supports that are `span` apart and reaches `overhang` past the right one. A downward force at the tip tries to lift the left end. So the left support force is `-p overhang / span` (a negative value means that this support must hold the beam down) and the right support force is `p (span + overhang) / span`. The largest [bending moment](https://en.wikipedia.org/wiki/Bending_moment) is `-p overhang`, at the right support. In the crate's example, a span of 6, an overhang of 2 and a force of 3 give -1 at the left support and a total length of 8.

**How it fits:** Use [OverhangUniform](#overhanguniform) for an even load. The same tip force on a beam that is built into a wall is [CantileverPoint](#cantileverpoint). Read the result with [reactions](#reactions), [at](#at) and [extremes](#extremes).

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `overhang`: how far the beam reaches past the right support. Above 0, finite. It is not the total length.
- `p`: the force at the tip, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `span` or `overhang` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a beam with one overhang and a force at its tip.

**Uncertainty:** Takes plain numbers only in this version; no uncertain reactions, `at` or extremes form is available.

### OverhangUniform

**In plain words:** Answers: what happens in a beam that rests on two supports and reaches past the right one, when an even load covers the whole beam? Use it for a roof beam that sticks out over a porch.

**More detail:** The total load is `w (span + overhang)`. By taking moments about the left support, the right support carries `w (span + overhang)^2 / (2 span)`. The left support carries `w (span^2 - overhang^2) / (2 span)`. In the crate's example, a span of 6, an overhang of 2 and `w` = 3 give 16 at the right support and 8 at the left support. This type has no exact formula for its largest values: use [search_extremes](#search_extremes).

**How it fits:** Use [OverhangPoint](#overhangpoint) for one force at the tip, and [SimpleUniform](#simpleuniform) when there is no overhang. Read the result with [reactions](#reactions) and [at](#at), and find the peaks with [search_extremes](#search_extremes).

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `overhang`: how far the beam reaches past the right support. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `span` or `overhang` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a beam with one overhang and an even load. This type has no exact extremes, so use `search_extremes`.

**Uncertainty:** Takes plain numbers only in this version; no uncertain reactions, `at` or extremes form is available.

## Several loads on one beam

### LoadedBeam

**In plain words:** Answers: what happens in a beam that carries many loads at the same time? Use it when one load type is not enough. It adds the effect of each load.

**More detail:** The [superposition principle](https://en.wikipedia.org/wiki/Superposition_principle) says that, for small bends, the effect of all loads together is the sum of the effects of each load alone. So this type handles any mix of `Point`, `Couple` and `Distributed` loads on one of four support pairs. A `Distributed` load has the load `w1` at the start and `w2` at the end, with a straight line between. In the crate's example, a force of 10 at the position 2 on a simple span of 4 gives 5 at the left support and a moment of 10 at the middle. The same force on a `FixedFree` span gives a moment of -20 at the wall. This type has no exact formula for its largest values: use [search_extremes](#search_extremes) and give the positions of all couples.

**How it fits:** Use the single-load types, such as [SimplePoint](#simplepoint) or [CantileverPoint](#cantileverpoint), when one load is enough. Read the result with [reactions](#reactions) and [at](#at), and find the peaks with [search_extremes](#search_extremes).

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `supports` (only for `LoadedBeam::new`): how the beam is held. One of `SimpleSimple` (two simple supports), `FixedFree` (a cantilever), `FixedFixed` (fixed at both ends) or `FixedSimple` (a propped cantilever).
- `loads`: a list of loads. Each one is a `Point` (force and position), a `Couple` (twist and position) or a `Distributed` load (start, end and the load at each of them). All positions are from 0 up to the length. For a `Distributed` load the end must be above the start. All numbers are finite. The list may be empty.
- Use one set of units for all inputs, for example metres and kilonewtons. `LoadedBeam::simple(length, loads)` makes a beam on two simple supports.

**Result:** A beam value. Use `reactions` and `at` on it. Use `search_extremes` for its largest values.

**It fails when:** It gives an error when `length` is not finite or is 0 or less; or a load number is not finite, a position is outside the beam, or a distributed load ends before it starts.

**Method:** Adds the effect of each load with the superposition rule: the effects of single loads add up.

**Uncertainty:** Takes plain numbers only in this Rust API; there is no uncertain form for this function.

## Influence lines (one unit force that moves along the beam)

![Two influence lines of a simple span: the left support force falls in a straight line from 1 to 0, and the bending moment at a section is a triangle with its peak under the section](../images/influence-lines.svg)

### influence_reaction_a

**In plain words:** Answers: how much of a moving weight does the left support carry? You get a number for each place of the weight. Multiply it by the weight.

**More detail:** An [influence line](https://en.wikipedia.org/wiki/Influence_line) shows what one unit force does at one place when the force stands at each position of the beam. For a unit force at the distance `load_x` from the left support, the left support carries `(span - load_x) / span`. The value is 1 when the force stands on the left support and 0 when it stands on the right support. Multiply the result by the real force. For example, `influence_reaction_a(4.0, 2.0)` gives 0.5.

**How it fits:** The right support is [influence_reaction_b](#influence_reaction_b); the two values add up to 1. For the shear or the bending moment at a section, use [influence_shear](#influence_shear) or [influence_moment](#influence_moment). Use [influence_reaction_a_batch](#influence_reaction_a_batch) for many positions.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `load_x`: where the unit force is, measured from the left support. From 0 up to the span.

**Result:** A number for one unit force. 1 means the left support carries all of it.

**It fails when:** It gives an error when `span` is 0 or less or not finite; `load_x` is outside the span or not finite.

**Method:** Uses the statics of a simple span: the two supports share the force by the distance to the force.

**Uncertainty:** `influence_reaction_a_u` (independent) or `influence_reaction_a_propagate` (correlated); `near_limit` warns at span and position bounds; no interior corner or jump makes an output unavailable.

**Sources:** Method: `docs/methods/influence.md#influence_reaction_a`. Source: derived in this repository, see the method section.

### influence_reaction_b

**In plain words:** Answers: how much of a moving weight does the right support carry? You get a number for each place of the weight. Multiply it by the weight.

**More detail:** For a unit force at the distance `load_x` from the left support, the right support carries `load_x / span`. The value is 0 when the force stands on the left support and 1 when it stands on the right support. This is the [influence line](https://en.wikipedia.org/wiki/Influence_line) of the right support. Multiply the result by the real force. For example, `influence_reaction_b(4.0, 2.0)` gives 0.5.

**How it fits:** The left support is [influence_reaction_a](#influence_reaction_a); the two values add up to 1. For the moment at a section, use [influence_moment](#influence_moment). Use [influence_reaction_b_batch](#influence_reaction_b_batch) for many positions.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `load_x`: where the unit force is, measured from the left support (not from the right one). From 0 up to the span.

**Result:** A number for one unit force.

**It fails when:** It gives an error when `span` is 0 or less or not finite; `load_x` is outside the span or not finite.

**Method:** Uses the statics of a simple span: the two supports share the force by the distance to the force.

**Uncertainty:** `influence_reaction_b_u` (independent) or `influence_reaction_b_propagate` (correlated); `near_limit` warns at span and position bounds; no interior corner or jump makes an output unavailable.

**Sources:** Method: `docs/methods/influence.md#influence_reaction_b`. Source: derived in this repository, see the method section.

### influence_shear

**In plain words:** Answers: how much shear (the sideways cutting force) does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

**More detail:** This is the [influence line](https://en.wikipedia.org/wiki/Influence_line) of the [shear force](https://en.wikipedia.org/wiki/Shear_force) at one section. When the unit force is left of the section (`load_x <= section`), the value is `-(load_x / span)`. When it is right of the section, the value is `(span - load_x) / span`. So the line jumps by 1 where the force crosses the section. A force exactly at the section counts as left of it, so the result is the value on the right side of the force. For example, `influence_shear(4.0, 2.0, 2.0)` gives -0.5.

**How it fits:** For the moment at the same section, use [influence_moment](#influence_moment). For a support force, use [influence_reaction_a](#influence_reaction_a). Use [influence_shear_batch](#influence_shear_batch) for many inputs, and give `section` first and `load_x` second.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `section`: the place that you look at, measured from the left support. From 0 up to the span.
- `load_x`: where the unit force is, measured from the left support. From 0 up to the span. Give `section` first, then `load_x`.

**Result:** The shear at the section for one unit force.

**It fails when:** It gives an error when `span` is 0 or less or not finite; `section` or `load_x` is outside the span or not finite.

**Method:** Uses the statics of a simple span: the shear is the left support force, less the unit force when it is left of the section.

**Uncertainty:** `influence_shear_u` (independent) or `influence_shear_propagate` (correlated); `near_limit` warns at span and position bounds; `load_x = section` is a jump, so the scalar output is unavailable (an error).

**Sources:** Method: `docs/methods/influence.md#influence_shear`. Source: derived in this repository, see the method section.

### influence_moment

**In plain words:** Answers: how much bending moment does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

**More detail:** This is the [influence line](https://en.wikipedia.org/wiki/Influence_line) of the [bending moment](https://en.wikipedia.org/wiki/Bending_moment) at one section. When `load_x <= section`, the value is `load_x (span - section) / span`. Otherwise it is `section (span - load_x) / span`. The line is a triangle that is 0 at both supports and has its peak under the section, where the value is `section (span - section) / span`. The unit is a length (moment for each unit of force). For example, `influence_moment(4.0, 2.0, 2.0)` gives 1.0, which is `span / 4`.

**How it fits:** A train of axles uses this idea: see [moving_max_moment_at](#moving_max_moment_at) and [moving_max_moment](#moving_max_moment). For the shear at the same section, use [influence_shear](#influence_shear). For the full response to a fixed force, use [SimplePoint](#simplepoint); for many inputs, use [influence_moment_batch](#influence_moment_batch).

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `section`: the place that you look at, measured from the left support. From 0 up to the span.
- `load_x`: where the unit force is, measured from the left support. From 0 up to the span. Give `section` first, then `load_x`.

**Result:** The bending moment at the section for one unit force, in length units.

**It fails when:** It gives an error when `span` is 0 or less or not finite; `section` or `load_x` is outside the span or not finite.

**Method:** Uses the statics of a simple span: the moment is the moment of the forces on one side of the section.

**Uncertainty:** `influence_moment_u` (independent) or `influence_moment_propagate` (correlated); `near_limit` warns at span and position bounds; `load_x = section` is a corner warning with the larger standard deviation; no value jump there makes the output unavailable.

**Sources:** Method: `docs/methods/influence.md#influence_moment`. Source: derived in this repository, see the method section.

## Batch functions (Rust library only)

The batch functions are in the Rust library only. They give many results in one call, with the same bits as the scalar function.

### influence_deflection

**In plain words:** Answers: how far does the beam bend at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

**Inputs:** `span`, `section`, `load_x`, `e`, `i`, in that order. All are finite; span, E and I are positive; positions are inside the span.

**Result:** The deflection influence ordinate, in length / force.

**It fails when:** An input is outside its range or a result is not finite.

**Method:** Uses the point-load beam equations.

**Uncertainty:** `influence_deflection_u` or `influence_deflection_propagate`; `near_limit` names span, position, E and I bounds within two standard deviations. No interior corner or jump makes this output unavailable.

**Sources:** Method: `docs/methods/influence.md#influence_deflection`. Source: not complete yet; the function is in docs/missing-citations.txt.

### influence_slope

**In plain words:** Answers: how much is the beam tilted at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

**Inputs:** `span`, `section`, `load_x`, `e`, `i`, in that order. All are finite; span, E and I are positive; positions are inside the span.

**Result:** The slope influence ordinate, in radians / force.

**It fails when:** An input is outside its range or a result is not finite.

**Method:** Uses the point-load beam equations.

**Uncertainty:** `influence_slope_u` or `influence_slope_propagate`; `near_limit` names span, position, E and I bounds within two standard deviations. No interior corner or jump makes this output unavailable.

**Sources:** Method: `docs/methods/influence.md#influence_slope`. Source: not complete yet; the function is in docs/missing-citations.txt.

### influence_reaction_a_batch

**In plain words:** Answers: what share of a moving weight does the left support carry, for many positions in one call?

**More detail:** A batch function does the same work as its scalar function for many inputs in one call. Each <abbr title="one set of inputs and its result in a batch call">lane</abbr> has the same bits, or the same error, as the scalar function with the inputs of that lane. The function allocates nothing: it works in chunks of at most 64 lanes on the stack. A wrong slice length gives a `BatchError` and nothing is written. A bad input in one lane does not stop the other lanes.

**How it fits:** Call [influence_reaction_a](#influence_reaction_a) for one position. Use the batch form when you draw a whole line; the other batch functions are [influence_reaction_b_batch](#influence_reaction_b_batch), [influence_shear_batch](#influence_shear_batch) and [influence_moment_batch](#influence_moment_batch). See also [batch_kernel](#batch_kernel).

**Inputs:**
- `span`: a slice of spans. Each above 0, finite.
- `load_x`: a slice of load positions, as long as `span`.
- `out`: a slice for the results, as long as `span`.

**Result:** One result for each lane, the same as `influence_reaction_a`. A wrong slice length gives `BatchError` and writes nothing.

**It fails when:** A slice has the wrong length. A lane with a bad input holds the error of the scalar function.

**Method:** Calls the scalar function for each lane, in chunks of 64.

**Uncertainty:** Takes plain numbers only; no uncertain batch form is available.

**Sources:** Same method as `influence_reaction_a`.

### influence_reaction_b_batch

**In plain words:** Answers: what share of a moving weight does the right support carry, for many positions in one call?

**More detail:** This is the batch form of [influence_reaction_b](#influence_reaction_b). Each <abbr title="one set of inputs and its result in a batch call">lane</abbr> has the same bits, or the same error, as the scalar function. The function allocates nothing: it works in chunks of at most 64 lanes on the stack. A wrong slice length gives a `BatchError` and nothing is written.

**How it fits:** Use [influence_reaction_a_batch](#influence_reaction_a_batch) for the left support. For one position, call [influence_reaction_b](#influence_reaction_b).

**Inputs:**
- `span`: a slice of spans. Each above 0, finite.
- `load_x`: a slice of load positions, as long as `span`.
- `out`: a slice for the results, as long as `span`.

**Result:** One result for each lane, the same as `influence_reaction_b`.

**It fails when:** A slice has the wrong length. A lane with a bad input holds the error of the scalar function.

**Method:** Calls the scalar function for each lane, in chunks of 64.

**Uncertainty:** Takes plain numbers only; no uncertain batch form is available.

**Sources:** Same method as `influence_reaction_b`.

### influence_shear_batch

**In plain words:** Answers: what shear does a moving weight cause at one section, for many inputs in one call?

**More detail:** This is the batch form of [influence_shear](#influence_shear). Each <abbr title="one set of inputs and its result in a batch call">lane</abbr> has the same bits, or the same error, as the scalar function. Pass the slices in the order `span`, `section`, `load_x`. The function allocates nothing and works in chunks of at most 64 lanes. A wrong slice length gives a `BatchError` and nothing is written.

**How it fits:** For one input, call [influence_shear](#influence_shear). For the moment at the same sections, use [influence_moment_batch](#influence_moment_batch).

**Inputs:**
- `span`, `section`, `load_x`: slices of the same length, in this order.
- `out`: a slice for the results, as long as `span`.

**Result:** One result for each lane, the same as `influence_shear`.

**It fails when:** A slice has the wrong length. A lane with a bad input holds the error of the scalar function.

**Method:** Calls the scalar function for each lane, in chunks of 64.

**Uncertainty:** Takes plain numbers only; no uncertain batch form is available.

**Sources:** Same method as `influence_shear`.

### influence_moment_batch

**In plain words:** Answers: what bending moment does a moving weight cause at one section, for many inputs in one call?

**More detail:** This is the batch form of [influence_moment](#influence_moment). Each <abbr title="one set of inputs and its result in a batch call">lane</abbr> has the same bits, or the same error, as the scalar function. Pass the slices in the order `span`, `section`, `load_x`. The function allocates nothing and works in chunks of at most 64 lanes. A wrong slice length gives a `BatchError` and nothing is written.

**How it fits:** For one input, call [influence_moment](#influence_moment). For the shear at the same sections, use [influence_shear_batch](#influence_shear_batch).

**Inputs:**
- `span`, `section`, `load_x`: slices of the same length, in this order.
- `out`: a slice for the results, as long as `span`.

**Result:** One result for each lane, the same as `influence_moment`.

**It fails when:** A slice has the wrong length. A lane with a bad input holds the error of the scalar function.

**Method:** Calls the scalar function for each lane, in chunks of 64.

**Uncertainty:** Takes plain numbers only; no uncertain batch form is available.

**Sources:** Same method as `influence_moment`.

### BatchError

**In plain words:** The error of a batch function when a slice has the wrong length.

**More detail:** Today the type has one kind, `LengthMismatch`. It names the slice, the length that is needed (the length of the first input slice) and the length that was found. The type is marked `non_exhaustive`, so more kinds can come later. It prints as text like `slice out has length 3, needed is 4`, and it works with the standard `Error` trait.

**How it fits:** The four batch functions return it: [influence_reaction_a_batch](#influence_reaction_a_batch), [influence_reaction_b_batch](#influence_reaction_b_batch), [influence_shear_batch](#influence_shear_batch) and [influence_moment_batch](#influence_moment_batch). A bad value in a lane is not a `BatchError`: it stays in the result of that lane.

**Inputs:** None. It is a type.

**Result:** `LengthMismatch` with the name of the slice, the length that is needed and the length found.

**It fails when:** Not applicable.

**Method:** Compares the length of each slice with the length of `span`.

**Uncertainty:** Takes plain numbers only in this Rust API; there is no uncertain form for this function.

### batch_kernel

**In plain words:** Tells which lane kernel the batch functions use.

**More detail:** The kernel is the piece of code that does the arithmetic for the lanes. It returns `"avx2"` when `simd` and `std` are enabled on x86_64 and the processor supports AVX2; it returns `"neon"` when `simd` is enabled on ARM64; otherwise it returns `"scalar"`. A compile-time `RICEMATH_BEAMS_FORCE_SCALAR` setting also selects `"scalar"`. a processor with AVX2, and NEON needs ARM64. This page shows the plain build, which gives `"scalar"`. Set `RICEMATH_BEAMS_FORCE_SCALAR` at compile time to test the scalar kernel. The kernel never changes the results.

**How it fits:** It reports on the batch functions, such as [influence_reaction_a_batch](#influence_reaction_a_batch). Use it in a test or a benchmark to log which kernel ran.

**Inputs:** None.

**Result:** The text `"avx2"`, `"neon"` or `"scalar"`, according to the enabled features, target and processor support described above.

**It fails when:** Never.

**Method:** Reports the selected lane kernel name. It is `"avx2"` on supported x86_64 builds with `simd` and `std`, `"neon"` on ARM64 builds with `simd`, and `"scalar"` otherwise or when `RICEMATH_BEAMS_FORCE_SCALAR` is set.

**Uncertainty:** Takes plain numbers only in this Rust API; there is no uncertain form for this function.

**Sources:** Method: `docs/methods/batch.md#batch_kernel`. Source: derived in this repository, see the method section.

## Moving loads and continuous beams

### moving_max_moment_at

**In plain words:** Answers: what is the largest bending moment at one chosen section when a train of wheel loads drives over a beam? Use it to check one place of a bridge.

**More detail:** A moving load, such as a truck on a bridge, is a train of [axle](https://en.wikipedia.org/wiki/Axle) forces. Axle 0 is at the position `front`, and each later axle trails it by the sum of the spacings. For each axle in turn, the function puts that axle at the section and adds `axle force × influence_moment` for every axle that is on the span; axles outside the span carry no load. It keeps the largest sum. If two positions give the same moment, it keeps the smaller `front`. In the crate's example, one axle of 10 on a span of 30 at the section 15 gives 75 (10 × 30 / 4), with `front` = 15.

**How it fits:** Use [moving_max_moment](#moving_max_moment) for the largest moment anywhere on the span. Each axle uses the [influence_moment](#influence_moment) idea. For one force that does not move, use [SimplePoint](#simplepoint).

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `section`: the place that you look at, measured from the left support. From 0 up to the span.
- `axles`: the forces of the axles, front axle first. At least one axle. Each is 0 or more, finite.
- `spacings`: the distances between neighbouring axles. One fewer than the axles. Each is above 0, finite. They are not positions.

**Result:** A `MovingMoment` with the largest `value`, the `section` and the position of the first axle (`front`).

**It fails when:** It gives an error when an input is not valid or the train is empty; the number of spacings is not one fewer than the axles (a length mismatch error); or the result is not finite.

**Method:** Tries the train with each axle in turn at the section, and keeps the largest moment.

**Uncertainty:** Takes plain numbers only in this Rust API; there is no uncertain form for this function.

**Sources:** Method: `docs/methods/moving.md#moving_max_moment_at`. Source: not complete yet; the function is in docs/missing-citations.txt.

### moving_max_moment

**In plain words:** Answers: what is the largest bending moment anywhere in the beam when a train of wheel loads drives over it, and where is it? The answer is not always at the middle.

**More detail:** A train of [axle](https://en.wikipedia.org/wiki/Axle) forces drives across a span, and this function finds the largest bending moment that it can cause at any section. It tries each group of neighbouring axles that can stand on the span. For each axle of the group it puts that axle and the resultant of the group at equal distances from the middle of the span, kept inside the places where the group is on the span. It keeps the largest moment and says where it is (`section`) and where the first axle stands (`front`). The answer is not always at the middle. In the crate's example, one axle of 10 on a span of 30 gives 75 at the section 15.

**How it fits:** Use [moving_max_moment_at](#moving_max_moment_at) when you care about one section only. Each axle uses the [influence_moment](#influence_moment) idea. The result is for a simple span; a beam on other supports needs [LoadedBeam](#loadedbeam) and [search_extremes](#search_extremes).

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `axles`: the forces of the axles, front axle first. At least one axle. Each is 0 or more, finite.
- `spacings`: the distances between neighbouring axles. One fewer than the axles. Each is above 0, finite. They are not positions.

**Result:** A `MovingMoment` with the largest `value`, its `section` and the position of the first axle (`front`).

**It fails when:** It gives an error when an input is not valid or the train is empty; the number of spacings is not one fewer than the axles (a length mismatch error); or the result is not finite.

**Method:** Searches the places of the train that can give the largest moment and keeps the largest one.

**Uncertainty:** Takes plain numbers only in this Rust API; there is no uncertain form for this function.

**Sources:** Method: `docs/methods/moving.md#moving_max_moment`. Source: not complete yet; the function is in docs/missing-citations.txt.

### continuous_span_ends

**In plain words:** Answers: what bending moments and shear forces act at the supports of a beam that lies over three or more supports? Use it for a floor beam that rests on several walls.

**More detail:** A continuous beam lies over three or more supports, so its inner supports cannot be found from static balance alone. The [three-moment equation](https://en.wikipedia.org/wiki/Theorem_of_three_moments) links the bending moments at three neighbouring supports. With the moment 0 at the two outer supports, these equations form a tridiagonal system that the function solves with the [Thomas algorithm](https://en.wikipedia.org/wiki/Tridiagonal_matrix_algorithm). It returns the bending moment and the shear force at both ends of each span. In the crate's example, two spans of 4 with `w` = 3 give a moment of -6 at the middle support, which is `-w length^2 / 8`.

**How it fits:** Use [continuous_at](#continuous_at) to look inside a span. The Rust function `continuous::continuous_extremes` gives the largest values of each span. For one span with known end moments, see [SimpleEndMoments](#simpleendmoments).

**Inputs:**
- `spans`: a fixed-size list with one `SpanLoad` for each span. A `SpanLoad` has `length` (above 0), `w` (even load for each unit of length, positive down), `p` (one point force, positive down, 0 for none) and `a` (where `p` acts, from the left support of that span, from 0 up to `length`). All finite. The outer two supports are simple. There must be at least one span.
- Prefer `f64`: long spans can overflow `f32`.

**Result:** One `SpanEnds` for each span: bending moments and shear forces at its left and right ends.

**It fails when:** It gives an error when the list is empty; a length is 0 or less; a number is not finite; `a` is outside its span; or a result is not finite.

**Method:** Uses the three-moment equation: a set of equations that links the moments at neighbouring supports.

**Uncertainty:** Takes plain numbers only in this Rust API; there is no uncertain form for this function.

**Sources:** Method: `docs/methods/continuous.md#continuous_span_ends`. Source `clapeyron1857` (Clapeyron, Benoit Paul Emile, 1857), locator missing: not read; the name is given for the reader.

### continuous_at

**In plain words:** Answers: what are shear, moment, slope and deflection at one place of a beam over several supports?

**More detail:** The state at one place is the sum of three simple-span parts: the uniform load, the point force and the end moments. The end moments come from the [three-moment equation](https://en.wikipedia.org/wiki/Theorem_of_three_moments), as in [continuous_span_ends](#continuous_span_ends). Each call solves all spans again. The position `x` is measured from the left support of the chosen span, not from the end of the beam. In the crate's example, two spans of 4 with `w` = 3 give a moment of -6 at the end of the first span.

**How it fits:** Call [continuous_span_ends](#continuous_span_ends) when you need only the support values. For a single span without continuity, use [SimpleUniform](#simpleuniform). The Rust function `continuous::continuous_extremes` finds the largest values of each span.

**Inputs:**
- `spans`: a fixed-size list with one `SpanLoad` for each span. A `SpanLoad` has `length` (above 0), `w` (even load for each unit of length, positive down), `p` (one point force, positive down, 0 for none) and `a` (where `p` acts, from the left support of that span, from 0 up to `length`). All finite. The outer two supports are simple. There must be at least one span.
- `span`: the number of the span, counted from 0.
- `x`: the place, measured from the left support of that span. From 0 up to its length.
- `e`: modulus of elasticity of the material (its stiffness). Above 0, finite.
- `i`: second moment of area of the cross section (how stiff its shape is). Above 0, finite. Use units that match the loads and lengths.

**Result:** A `Response` with `shear`, `moment`, `slope` and `deflection`.

**It fails when:** It gives an error when the spans are not valid (as for `continuous_span_ends`); `span` is not below the number of spans; `x` is outside the span; or `e` or `i` is not above 0 or not finite.

**Method:** Solves the three-moment equation for all spans, then adds the effect of the loads on the chosen span.

**Uncertainty:** Takes plain numbers only in this Rust API; there is no uncertain form for this function.

**Sources:** Method: `docs/methods/continuous.md#continuous_at`. Source `clapeyron1857` (Clapeyron, Benoit Paul Emile, 1857), locator missing: not read; the name is given for the reader.

## Finding the largest values

### search_extremes

**In plain words:** Answers: where is the bending moment largest, and where does the beam bend most? Use it for a beam type that has no exact answer.

**More detail:** A peak of the [bending moment](https://en.wikipedia.org/wiki/Bending_moment) lies where the [shear force](https://en.wikipedia.org/wiki/Shear_force) is zero, and a peak of the [deflection](https://en.wikipedia.org/wiki/Deflection_(engineering)) lies where the slope of the beam is zero. The function cuts the beam into 64 equal panels and takes the 65 panel ends as candidates. Where the shear (or the slope of the beam) changes sign inside a panel, it refines the place by [bisection](https://en.wikipedia.org/wiki/Bisection_method) (at most 200 steps). It also tries each couple position. The value of largest absolute value wins, and on a tie the smaller position wins. The search is bounded: two sign changes in one panel can be missed.

**How it fits:** Use [extremes](#extremes) first when the type has an exact form: it is exact and faster. Use `search_extremes` for [SimplePartialUniform](#simplepartialuniform), [SimpleCouple](#simplecouple), [ProppedPoint](#proppedpoint), [OverhangUniform](#overhanguniform) and [LoadedBeam](#loadedbeam). It calls [at](#at) many times.

**Inputs:**
- `beam`: any beam value of this library.
- `e`: modulus of elasticity (stiffness of the material). Above 0, finite.
- `i`: second moment of area (stiffness of the cross-section shape). Above 0, finite.
- `couples`: the positions of all couples on the beam, each from 0 up to the length of the beam. Use an empty list when there are none. If you leave one out, the search can miss a peak.

**Result:** An `Extremes` value: the largest moment and the largest deflection, each with its position.

**It fails when:** It gives an error when `e` or `i` is not above 0 or not finite; a couple position is outside the beam; the beam gives an error; or a result is not finite.

**Method:** Looks at many points of the beam and refines the best ones. It can miss two peaks very close together.

**Uncertainty:** Takes plain numbers only in this Rust API; there is no uncertain form for this function.

**Sources:** Method: `docs/methods/search.md#search_extremes`. Source: not complete yet; the function is in docs/missing-citations.txt.

## The whole check of one beam in one call

### beam_check

**Status:** In Rust (`ricemath_beams::whole_task::beam_check`, not in the crate root), C (`rm_beams_beam_check`), WebAssembly (`beamCheck`), Python (`beam_check`) Java (`beamCheck`), Go (`BeamCheck`), MATLAB/Octave (`ricemath.beams.beam_check`), Perl (`beam_check`), R (`beam_check`), Fortran (`rm_beams_beam_check`) and Excel through Office.js and the XLL (`BEAMS.BEAM_CHECK`). Language exclusions are documented in `docs/language-coverage.md`.

**In plain words:** Answers: what do the supports carry, how large is the shear, where and how large are the moment and the deflection, and how large is the bending stress? One call gives one record, so you do not select and join small functions.

**More detail:** The function builds the beam of the case with the type of the same name, reads the reactions, and takes the largest moment and deflection from `extremes` (from `search_extremes` for the propped beam with a point force). The largest shear is the larger of `|V|` at `x = 0` and just before `x = length`. The stress is `|moment| * extreme_fibre / i`. The span ratio is `length / |deflection|`. The record is a calculation, not a design check: it has no permitted stress and no safety factor.

**How it fits:** For one value or one position use [reactions](#reactions), [extremes](#extremes) or [at](#at). For a measured input use `SimplePoint::new_u`, `reactions_u` and `extremes_u` of the measured beam types (see [Uncertainty in Rust](#uncertainty-in-rust)); there is no `beam_check_u`, because the position of the extreme value can change with the inputs.

**Inputs:** The crate has no units: use one set, for example N, m and Pa.
- `length`: length of the beam, in m. Above 0, finite.
- `case`: one of `SimplePoint {a, p}`, `SimpleUniform {w}`, `CantileverPoint {a, p}`, `CantileverUniform {w}`, `FixedPoint {a, p}`, `FixedUniform {w}`, `ProppedPoint {a, p}`, `ProppedUniform {w}`. `a` in m from the left end, `p` in N and `w` in N/m, downward positive.
- `e`: modulus of elasticity, in Pa. Above 0, finite.
- `i`: second moment of area, in m4. Above 0, finite.
- `extreme_fibre`: distance from the neutral axis to the outer edge, in m. Above 0, finite.

**Result:** A `BeamCheck`: `reactions`, `largest_shear`, `extremes` (moment and deflection, each with value and `x`), `stress` and `span_ratio` (`None` when the deflection is 0). A downward load gives a negative deflection.

**Example:** A simple span of 6 m with 10000 N/m, `e` 210e9 Pa, `i` 8.356e-5 m4, `extreme_fibre` 0.15 m gives support forces of 30000 N, a largest shear of 30000 N, a moment of 45000 N m at `x` 3, a deflection of -0.0096167 m at `x` 3, a stress of 80780277.6 Pa and a span ratio of 623.9.

**It fails when:** It gives `InvalidInput` with the name of the first bad argument (`length`, the case inputs, `e`, `i`, `extreme_fibre`), or `NoValue` when a result is not finite.

**Method:** Joins the existing functions; no formula is written twice.

**Uncertainty:** Takes plain numbers only.

**Sources:** Method: `docs/methods/whole_task.md#beam_check`. Source: not complete yet; the function is in docs/missing-citations.txt.

## Reading the results of a beam

### length

**In plain words:** Answers: how long is this beam? The positions that you can ask about run from 0 up to this length.

**More detail:** This is the total length of the beam. For a beam with an overhang, it includes the overhang: a span of 6 with an overhang of 2 has the length 8. The positions that you can ask about run from 0 up to this value.

**How it fits:** Use it to check a position before you call [at](#at). The other readers of a beam are [reactions](#reactions) and [extremes](#extremes).

**Inputs:**
- No inputs besides the beam.

**Result:** The total length, in your length unit.

**It fails when:** It does not fail.

**Method:** Returns the length that you gave when you made the beam.

**Uncertainty:** Takes plain numbers only in this Rust API; there is no uncertain form for this function.

### reactions

**In plain words:** Answers: how hard does each support push or hold the beam? Use it to size a post or a bolt.

**More detail:** A reaction is the force with which a support pushes back on the beam. `force_a` is at the left end and `force_b` is at the right end; both are positive when they push up. `moment_a` and `moment_b` are the holding moments of fixed ends: they are negative for a downward load, and 0 at a simple support. `force_b` is 0 when the beam has no second support. A negative force means that the beam wants to lift off that support. For example, a force of 10 in the middle of a span of 4 gives 5 and 5.

**How it fits:** Make a beam first, for example with [SimplePoint](#simplepoint) or [LoadedBeam](#loadedbeam). The sum of the support forces equals the total downward load. For the state inside the beam, use [at](#at).

**Inputs:**
- No inputs besides the beam.

**Result:** A `Reactions` value: `force_a` and `force_b` (positive means up) and `moment_a` and `moment_b` (the holding moments of fixed ends; 0 for simple supports).

**It fails when:** It gives an error when a result is not finite in the number type (a no-value error).

**Method:** Uses the statics of the beam and the textbook equations of its type.

**Uncertainty:** `reactions_u` on a supported measured beam; see its kind above for limits, corner warnings and unavailable outputs.

### at

**In plain words:** Answers: what are shear, bending moment, slope and deflection at one place of the beam? Use it to draw a diagram.

**More detail:** The [shear force](https://en.wikipedia.org/wiki/Shear_force) `V` is the rate at which the [bending moment](https://en.wikipedia.org/wiki/Bending_moment) `M` changes along the beam (`V = dM/dx`). The slope is the rate at which the [deflection](https://en.wikipedia.org/wiki/Deflection_(engineering)) changes, in [radians](https://en.wikipedia.org/wiki/Radian) for small angles. The shear and the moment do not depend on `e` and `i`. The slope and the deflection do: they scale with `1 / (e i)`. At a point force, the shear is the value on the right side; at a couple, the moment is the value on the right side. For example, a force of 10 in the middle of a span of 4, with `e` = `i` = 1, gives a moment of 10 and a deflection of about -13.33 at the middle.

**How it fits:** Call it on a beam from [SimplePoint](#simplepoint), [LoadedBeam](#loadedbeam) or any other type. Call it for many `x` to draw the diagrams. For the peaks, use [extremes](#extremes) or [search_extremes](#search_extremes).

**Inputs:**
- `x`: the place, from 0 up to the length of the beam, finite.
- `e`: modulus of elasticity (stiffness of the material). Above 0, finite.
- `i`: second moment of area (stiffness of the cross-section shape). Above 0, finite.

**Result:** A `Response` with `shear`, `moment`, `slope` (in radians) and `deflection`. A downward load gives a negative deflection.

**It fails when:** It gives an error when `x` is outside the beam or not finite; `e` or `i` is not above 0 or not finite; or a result is not finite.

**Method:** Evaluates the textbook equations of the beam type at `x`.

**Uncertainty:** `at_u` on a supported measured beam; see its kind above for limits, corner warnings and unavailable outputs.

### extremes

**In plain words:** Answers: what is the largest bending moment, and the largest bend, of this beam, and where are they? Types that have an exact form give it directly.

**More detail:** "Exact" means that a formula gives the peak, without a search. The result holds the [bending moment](https://en.wikipedia.org/wiki/Bending_moment) and the [deflection](https://en.wikipedia.org/wiki/Deflection_(engineering)) of largest absolute value; each keeps its sign and comes with its position `x` (the smaller one on a tie). For example, a span of 6 with 10 kN/m gives a moment of 45 at `x` = 3. Types with this method are [SimplePoint](#simplepoint), [SimpleUniform](#simpleuniform), [SimpleTriangular](#simpletriangular), [CantileverPoint](#cantileverpoint), [CantileverUniform](#cantileveruniform), [CantileverEndCouple](#cantileverendcouple), [CantileverPartialUniform](#cantileverpartialuniform), [CantileverTriangular](#cantilevertriangular), [FixedPoint](#fixedpoint), [FixedUniform](#fixeduniform), [ProppedUniform](#proppeduniform) and [OverhangPoint](#overhangpoint).

**How it fits:** For every other type, use [search_extremes](#search_extremes). To read one place, use [at](#at). To read the support forces, use [reactions](#reactions).

**Inputs:**
- `e`: modulus of elasticity. Above 0, finite.
- `i`: second moment of area. Above 0, finite.

**Result:** An `Extremes` value: the largest moment and the largest deflection, each with its position `x`.

**It fails when:** It gives an error when `e` or `i` is not above 0 or not finite; or a result is not finite.

**Method:** Uses the exact textbook equations for the peak of that beam type. Types without this method use `search_extremes`.

**Uncertainty:** `extremes_u` on a supported measured beam; see its kind above for limits, corner warnings and unavailable outputs.

## Uncertainty in Rust

Keep the plain call when the inputs are exact. To include [measurement uncertainty](https://en.wikipedia.org/wiki/Measurement_uncertainty), use
`Measured::new(value, std_dev)` for each input and the `_u` form of the call.
`Measured::exact(value)` marks a known constant. Check each output's warning.
`Measured` is the type of the shared ricemath number crate, so the ricemath libraries share it. Read it with `value()` and `std_dev()`.

```rust
use ricemath_beams::{influence::influence_reaction_a_u, uncertain::Measured};
let plain = ricemath_beams::influence_reaction_a(4.0_f64, 1.0)?;
let measured = influence_reaction_a_u(Measured::exact(4.0), Measured::new(1.0, 0.01)?)?;
assert_eq!(plain.to_bits(), measured.value.to_bits());
assert!(measured.std_dev > 0.0);
# Ok::<(), Box<dyn core::error::Error>>(())
```

All six Rust influence functions have `_u` calls. Measured beams currently support
`SimplePoint`, `SimpleUniform`, `SimpleTriangular`, `CantileverPoint`, `CantileverUniform`,
`CantileverTriangular`, `CantileverEndCouple`, `FixedUniform`, and `ProppedUniform`.
Call `new_u` with measured constructor arguments, then `reactions_u()`, `at_u(x, e, i)`
or `extremes_u(e, i)`. Other beam kinds do not yet have measured forms.

The `_propagate` forms return the gradient and accept an optional correlation matrix.
Their arrays follow constructor argument order, then the method arguments. A warning
names inputs whose uncertainty reaches a limit or corner. Near a point load, shear can
be unavailable while moment, slope, and deflection remain available. Each result field
reports its own availability. Formatting an available result shows its warning.

## Optional uncertainty in Ada, Fortran and COBOL

Plain calls do not change. In Ada and Fortran, use a measured value and standard
deviation for each input with the same function name. The language pages show
plain and measured calls side by side, notes and correlation matrices:
[Ada](../ada.md#numbers-with-uncertainty) and
[Fortran](../../fortran/README.md#numbers-with-uncertainty).

COBOL uses paragraphs ending in `-U` from `cobol/copy/rm-uncertain-calls.cpy`,
with array storage from `rm-uncertain.cpy`. The plain call comes first:

```cobol
call static "rm_beams_influence_reaction_a" using
    by value rm-value-u(1) rm-value-u(2)
    by reference plain-result rm-beams-error-detail returning rm-status-u
end-call
perform rm-beams-influence-reaction-a-u
```

For the measured call, set `rm-value-u` and `rm-std-dev-u` in the plain input order.
A zero deviation is exact. Keep `rm-corr-pointer-u` null for independent inputs,
or point it at a row-major correlation matrix. Beam calls also set `rm-kind-u`.
The paragraphs call the C functions ending in `_propagate`.
Check `rm-status-u`, each `rm-note-u`, and then `rm-out-value-u`,
`rm-out-std-dev-u` and `rm-gradient-u`. Gradients are output-major, with one
entry per input. Note kind is `mod(note,256)` and the input position is
`integer(note/256)`, starting at one. `rm-beams-note-text-u` returns text for the
first output in `rm-note-pointer-u`. A `near_limit` note (kind 1) keeps success;
an unavailable output (kind 2) has a jump and must not be read. Other outputs
remain available. `cobol/example/uncertain.cob` shows and tests how to read the
text and name the input. Errors name their reason in `rm-beams-error-detail`.

## COBOL

The COBOL page is [cobol/README.md](../../cobol/README.md). COBOL has paragraphs for
`loaded_reactions`, `loaded_at`, `loaded_extremes`, `moving_max_moment`,
`moving_max_moment_at`, `continuous_span_ends` and `continuous_at`, in double and
single precision. The paragraphs are in `cobol/copy/rm-functions-calls.cpy`. A call
that fails gives a status other than 0 in `rm-fn-status` and names the input in
`rm-field`. COBOL does not offer `length`, the batch calls, `search_extremes`,
`continuous_extremes`, `stiffness_solve` and `stiffness_at`: they are for Rust, or
have no paragraph yet. For one example with its real output, see the COBOL page.


## Stiffness method in the Excel XLL

The Excel XLL adds `BEAMS.STIFFNESS_SOLVE` and `BEAMS.STIFFNESS_AT` (Rust `stiffness::stiffness_solve` and `stiffness::stiffness_at`). Both take 1 to 16 spans, each as length (L), e (F/L²), i (L⁴), a load count and five cells per load (kind 0 point, 1 couple, 2 distributed; four arguments), and one node code per node (0 free, 1 pinned, 2 fixed). `STIFFNESS_SOLVE` returns 8 cells per span: end forces (F), end moments (F L), end deflections (L) and slopes (rad). `STIFFNESS_AT` takes a zero-based span and x (L), and returns shear (F), moment (F L), slope (rad) and upward deflection (L). A bad input gives `#NUM!`. There are no `_f32` or uncertain forms in the XLL; the reason is that the XLL uses `double` only. See [the XLL page](https://github.com/ricemath/ricemath-beams/blob/main/docs/excel-xll.md).

## Loaded beams in Ada, Excel, Perl and the Excel XLL

`LoadedBeam` has three calls in the C library: `loaded_reactions`, `loaded_at` and `loaded_extremes`. Ada has them in the package `Ricemath_Beams.Superposition` (`Loaded_Reactions`, `Loaded_At`, `Loaded_Extremes`). Excel (Office.js) has `BEAMS.LOADED_REACTIONS`, `BEAMS.LOADED_AT` and `BEAMS.LOADED_EXTREMES`. Perl has `loaded_reactions`, `loaded_at` and `loaded_extremes`, each with an `_f32` form. The Excel XLL has the same three names and `BEAMS.REACTIONS`. The XLL forms with an uncertainty for `reactions` and `extremes` are not written yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

