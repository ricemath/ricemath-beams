# ricemath-beams

**Languages:** [Rust](https://github.com/ricemath/ricemath-beams/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-beams/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-beams/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-beams/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-beams/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-beams/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-beams/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-beams/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-beams/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-beams/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-beams/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-beams/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-beams/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-beams/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-beams/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-beams/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-beams/blob/main/docs/pages/under-construction.md#vb)

## In plain words

A beam is a long, stiff bar that carries weight, like a joist under a floor or a shelf on a wall. When a weight sits on a beam, the beam bends a little. This library tells you how much it bends and how hard the beam and its supports work. You give it the length of the beam, how it is held and what weight it carries. It gives back numbers that you can check against a limit. Engineers, builders, students and design programs use it. For example, give it a 4 metre beam on two supports with a weight of 10 kilonewtons in the middle (a kilonewton is a force of about 100 kilograms of weight). It answers that each support carries 5 kilonewtons.

## Words to know

- **Beam**: a long bar that carries weight across a gap.
- **Span**: the distance between two supports.
- **Support**: a place that holds the beam up. A simple support lets the beam turn. A fixed support holds the beam firmly and stops it from turning.
- **Cantilever**: a beam that is held at one end only. The other end is free.
- **Propped cantilever**: a beam that is fixed at one end and rests on a simple support at the other end.
- **Overhang**: the part of a beam that reaches past a support.
- **Continuous beam**: one beam that lies over three or more supports.
- **Force**: a push or a pull. A weight is a force that pulls down. Down is positive in this library.
- **Kilonewton (kN)**: a unit of force. One kilonewton is about the weight of 100 kilograms.
- **Point force**: a force that acts at one place.
- **Even (uniform) load**: a load that is spread equally along the beam. It is given as force for each unit of length.
- **Couple**: a pure twist at one place. It is given as force times length. Clockwise is positive.
- **Reaction**: the force with which a support pushes back on the beam.
- **Shear**: the sideways cutting force inside the beam at one place.
- **Bending moment**: how hard the load tries to bend the beam at one place. It is positive when the beam sags.
- **Slope**: how much the beam is tilted at one place, in radians.
- **Deflection**: how far the beam moves from its straight line. It is negative when the beam bends down.
- **Modulus of elasticity (`e`)**: how stiff the material is. Steel is stiffer than wood.
- **Second moment of area (`i`)**: how stiff the shape of the cross section is. A tall beam is stiffer than a flat one.
- **Influence line**: a graph that shows what one unit weight does at one place when it stands at each position of the beam.
- **Axle train**: a row of wheel loads, like a truck, that drives over the beam.
- **Superposition**: adding the effects of single loads to get the effect of all loads.
- **Units**: the library has no units. Use one set of units for all inputs. Metres and kilonewtons are a good choice.
- **Result type**: every function that can fail gives back either a value or an `Error`. The error names the input that is wrong.

The names below are the Rust names of the crate root. The other language pages use the same words for the same functions.

## Beams on two simple supports

### SimplePoint

**In plain words:** Answers: what happens in a beam that rests on two supports, with one heavy weight on it? Use it for a plank on two blocks with one load.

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

### influence_reaction_a

**In plain words:** Answers: how much of a moving weight does the left support carry? You get a number for each place of the weight. Multiply it by the weight.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `load_x`: where the unit force is, measured from the left support. From 0 up to the span.

**Result:** A number for one unit force. 1 means the left support carries all of it.

**It fails when:** It gives an error when `span` is 0 or less or not finite; `load_x` is outside the span or not finite.

**Method:** Uses the statics of a simple span: the two supports share the force by the distance to the force.

**Uncertainty:** `influence_reaction_a_u` (independent) or `influence_reaction_a_propagate` (correlated); `near_limit` warns at span and position bounds; no interior corner or jump makes an output unavailable.

### influence_reaction_b

**In plain words:** Answers: how much of a moving weight does the right support carry? You get a number for each place of the weight. Multiply it by the weight.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `load_x`: where the unit force is, measured from the left support (not from the right one). From 0 up to the span.

**Result:** A number for one unit force.

**It fails when:** It gives an error when `span` is 0 or less or not finite; `load_x` is outside the span or not finite.

**Method:** Uses the statics of a simple span: the two supports share the force by the distance to the force.

**Uncertainty:** `influence_reaction_b_u` (independent) or `influence_reaction_b_propagate` (correlated); `near_limit` warns at span and position bounds; no interior corner or jump makes an output unavailable.

### influence_shear

**In plain words:** Answers: how much shear (the sideways cutting force) does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `section`: the place that you look at, measured from the left support. From 0 up to the span.
- `load_x`: where the unit force is, measured from the left support. From 0 up to the span. Give `section` first, then `load_x`.

**Result:** The shear at the section for one unit force.

**It fails when:** It gives an error when `span` is 0 or less or not finite; `section` or `load_x` is outside the span or not finite.

**Method:** Uses the statics of a simple span: the shear is the left support force, less the unit force when it is left of the section.

**Uncertainty:** `influence_shear_u` (independent) or `influence_shear_propagate` (correlated); `near_limit` warns at span and position bounds; `load_x = section` is a jump, so the scalar output is unavailable (an error).

### influence_moment

**In plain words:** Answers: how much bending moment does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `section`: the place that you look at, measured from the left support. From 0 up to the span.
- `load_x`: where the unit force is, measured from the left support. From 0 up to the span. Give `section` first, then `load_x`.

**Result:** The bending moment at the section for one unit force, in length units.

**It fails when:** It gives an error when `span` is 0 or less or not finite; `section` or `load_x` is outside the span or not finite.

**Method:** Uses the statics of a simple span: the moment is the moment of the forces on one side of the section.

**Uncertainty:** `influence_moment_u` (independent) or `influence_moment_propagate` (correlated); `near_limit` warns at span and position bounds; `load_x = section` is a corner warning with the larger standard deviation; no value jump there makes the output unavailable.

## Batch functions (Rust library only)

The batch functions are in the Rust library only. They give many results in one call, with the same bits as the scalar function.

### influence_deflection

**In plain words:** Answers: how far does the beam bend at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

**Inputs:** `span`, `section`, `load_x`, `e`, `i`, in that order. All are finite; span, E and I are positive; positions are inside the span.

**Result:** The deflection influence ordinate, in length / force.

**It fails when:** An input is outside its range or a result is not finite.

**Method:** Uses the point-load beam equations.

**Uncertainty:** `influence_deflection_u` or `influence_deflection_propagate`; `near_limit` names span, position, E and I bounds within two standard deviations. No interior corner or jump makes this output unavailable.

### influence_deflection

**In plain words:** Answers: how far does the beam bend at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

**Inputs:** `span`, `section`, `load_x`, `e`, `i`, in that order. All are finite; span, E and I are positive; positions are inside the span.

**Result:** The deflection influence ordinate, in length / force.

**It fails when:** An input is outside its range or a result is not finite.

**Method:** Uses the point-load beam equations.

**Uncertainty:** `influence_deflection_u` or `influence_deflection_propagate`; `near_limit` names span, position, E and I bounds within two standard deviations. No interior corner or jump makes this output unavailable.

### influence_slope

**In plain words:** Answers: how much is the beam tilted at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

**Inputs:** `span`, `section`, `load_x`, `e`, `i`, in that order. All are finite; span, E and I are positive; positions are inside the span.

**Result:** The slope influence ordinate, in radians / force.

**It fails when:** An input is outside its range or a result is not finite.

**Method:** Uses the point-load beam equations.

**Uncertainty:** `influence_slope_u` or `influence_slope_propagate`; `near_limit` names span, position, E and I bounds within two standard deviations. No interior corner or jump makes this output unavailable.

### influence_reaction_a_batch

**In plain words:** Answers: what share of a moving weight does the left support carry, for many positions in one call?

**Inputs:**
- `span`: a slice of spans. Each above 0, finite.
- `load_x`: a slice of load positions, as long as `span`.
- `out`: a slice for the results, as long as `span`.

**Result:** One result for each lane, the same as `influence_reaction_a`. A wrong slice length gives `BatchError` and writes nothing.

**It fails when:** A slice has the wrong length. A lane with a bad input holds the error of the scalar function.

**Method:** Calls the scalar function for each lane, in chunks of 64.

**Uncertainty:** `influence_reaction_a_batch_u` (independent) or `influence_reaction_a_batch_propagate` (correlated); `near_limit` warns at span and position bounds; no interior corner or jump makes an output unavailable.

### influence_reaction_b_batch

**In plain words:** Answers: what share of a moving weight does the right support carry, for many positions in one call?

**Inputs:**
- `span`: a slice of spans. Each above 0, finite.
- `load_x`: a slice of load positions, as long as `span`.
- `out`: a slice for the results, as long as `span`.

**Result:** One result for each lane, the same as `influence_reaction_b`.

**It fails when:** A slice has the wrong length. A lane with a bad input holds the error of the scalar function.

**Method:** Calls the scalar function for each lane, in chunks of 64.

**Uncertainty:** `influence_reaction_b_batch_u` (independent) or `influence_reaction_b_batch_propagate` (correlated); `near_limit` warns at span and position bounds; no interior corner or jump makes an output unavailable.

### influence_shear_batch

**In plain words:** Answers: what shear does a moving weight cause at one section, for many inputs in one call?

**Inputs:**
- `span`, `section`, `load_x`: slices of the same length, in this order.
- `out`: a slice for the results, as long as `span`.

**Result:** One result for each lane, the same as `influence_shear`.

**It fails when:** A slice has the wrong length. A lane with a bad input holds the error of the scalar function.

**Method:** Calls the scalar function for each lane, in chunks of 64.

**Uncertainty:** `influence_shear_batch_u` (independent) or `influence_shear_batch_propagate` (correlated); `near_limit` warns at span and position bounds; no interior corner or jump makes an output unavailable.

### influence_moment_batch

**In plain words:** Answers: what bending moment does a moving weight cause at one section, for many inputs in one call?

**Inputs:**
- `span`, `section`, `load_x`: slices of the same length, in this order.
- `out`: a slice for the results, as long as `span`.

**Result:** One result for each lane, the same as `influence_moment`.

**It fails when:** A slice has the wrong length. A lane with a bad input holds the error of the scalar function.

**Method:** Calls the scalar function for each lane, in chunks of 64.

**Uncertainty:** `influence_moment_batch_u` (independent) or `influence_moment_batch_propagate` (correlated); `near_limit` warns at span and position bounds; no interior corner or jump makes an output unavailable.

### BatchError

**In plain words:** The error of a batch function when a slice has the wrong length.

**Inputs:** None. It is a type.

**Result:** `LengthMismatch` with the name of the slice, the length that is needed and the length found.

**It fails when:** Not applicable.

**Method:** Compares the length of each slice with the length of `span`.

**Uncertainty:** Takes plain numbers only in this Rust API; there is no uncertain form for this function.

### batch_kernel

**In plain words:** Tells which lane kernel the batch functions use.

**Inputs:** None.

**Result:** The text `"scalar"`.

**It fails when:** Never.

**Method:** Returns a fixed text.

**Uncertainty:** Takes plain numbers only in this Rust API; there is no uncertain form for this function.

## Moving loads and continuous beams

### moving_max_moment_at

**In plain words:** Answers: what is the largest bending moment at one chosen section when a train of wheel loads drives over a beam? Use it to check one place of a bridge.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `section`: the place that you look at, measured from the left support. From 0 up to the span.
- `axles`: the forces of the axles, front axle first. At least one axle. Each is 0 or more, finite.
- `spacings`: the distances between neighbouring axles. One fewer than the axles. Each is above 0, finite. They are not positions.

**Result:** A `MovingMoment` with the largest `value`, the `section` and the position of the first axle (`front`).

**It fails when:** It gives an error when an input is not valid or the train is empty; the number of spacings is not one fewer than the axles (a length mismatch error); or the result is not finite.

**Method:** Tries the train at the places where an axle is at the section or at a support, and keeps the largest moment.

**Uncertainty:** Takes plain numbers only in this Rust API; there is no uncertain form for this function.

### moving_max_moment

**In plain words:** Answers: what is the largest bending moment anywhere in the beam when a train of wheel loads drives over it, and where is it? The answer is not always at the middle.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `axles`: the forces of the axles, front axle first. At least one axle. Each is 0 or more, finite.
- `spacings`: the distances between neighbouring axles. One fewer than the axles. Each is above 0, finite. They are not positions.

**Result:** A `MovingMoment` with the largest `value`, its `section` and the position of the first axle (`front`).

**It fails when:** It gives an error when an input is not valid or the train is empty; the number of spacings is not one fewer than the axles (a length mismatch error); or the result is not finite.

**Method:** Searches the places of the train that can give the largest moment and keeps the largest one.

**Uncertainty:** Takes plain numbers only in this Rust API; there is no uncertain form for this function.

### continuous_span_ends

**In plain words:** Answers: what bending moments and shear forces act at the supports of a beam that lies over three or more supports? Use it for a floor beam that rests on several walls.

**Inputs:**
- `spans`: a fixed-size list with one `SpanLoad` for each span. A `SpanLoad` has `length` (above 0), `w` (even load for each unit of length, positive down), `p` (one point force, positive down, 0 for none) and `a` (where `p` acts, from the left support of that span, from 0 up to `length`). All finite. The outer two supports are simple. There must be at least one span.
- Prefer `f64`: long spans can overflow `f32`.

**Result:** One `SpanEnds` for each span: bending moments and shear forces at its left and right ends.

**It fails when:** It gives an error when the list is empty; a length is 0 or less; a number is not finite; `a` is outside its span; or a result is not finite.

**Method:** Uses the three-moment equation: a set of equations that links the moments at neighbouring supports.

**Uncertainty:** Takes plain numbers only in this Rust API; there is no uncertain form for this function.

### continuous_at

**In plain words:** Answers: what are shear, moment, slope and deflection at one place of a beam over several supports?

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

## Finding the largest values

### search_extremes

**In plain words:** Answers: where is the bending moment largest, and where does the beam bend most? Use it for a beam type that has no exact answer.

**Inputs:**
- `beam`: any beam value of this library.
- `e`: modulus of elasticity (stiffness of the material). Above 0, finite.
- `i`: second moment of area (stiffness of the cross-section shape). Above 0, finite.
- `couples`: the positions of all couples on the beam, each from 0 up to the length of the beam. Use an empty list when there are none. If you leave one out, the search can miss a peak.

**Result:** An `Extremes` value: the largest moment and the largest deflection, each with its position.

**It fails when:** It gives an error when `e` or `i` is not above 0 or not finite; a couple position is outside the beam; the beam gives an error; or a result is not finite.

**Method:** Looks at many points of the beam and refines the best ones. It can miss two peaks very close together.

**Uncertainty:** Takes plain numbers only in this Rust API; there is no uncertain form for this function.

## Reading the results of a beam

### length

**In plain words:** Answers: how long is this beam? The positions that you can ask about run from 0 up to this length.

**Inputs:**
- No inputs besides the beam.

**Result:** The total length, in your length unit.

**It fails when:** It does not fail.

**Method:** Returns the length that you gave when you made the beam.

**Uncertainty:** Takes plain numbers only in this Rust API; there is no uncertain form for this function.

### reactions

**In plain words:** Answers: how hard does each support push or hold the beam? Use it to size a post or a bolt.

**Inputs:**
- No inputs besides the beam.

**Result:** A `Reactions` value: `force_a` and `force_b` (positive means up) and `moment_a` and `moment_b` (the holding moments of fixed ends; 0 for simple supports).

**It fails when:** It gives an error when a result is not finite in the number type (a no-value error).

**Method:** Uses the statics of the beam and the textbook equations of its type.

**Uncertainty:** `reactions_u` on a supported measured beam; see its kind above for limits, corner warnings and unavailable outputs.

### at

**In plain words:** Answers: what are shear, bending moment, slope and deflection at one place of the beam? Use it to draw a diagram.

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

**Inputs:**
- `e`: modulus of elasticity. Above 0, finite.
- `i`: second moment of area. Above 0, finite.

**Result:** An `Extremes` value: the largest moment and the largest deflection, each with its position `x`.

**It fails when:** It gives an error when `e` or `i` is not above 0 or not finite; or a result is not finite.

**Method:** Uses the exact textbook equations for the peak of that beam type. Types without this method use `search_extremes`.

**Uncertainty:** `extremes_u` on a supported measured beam; see its kind above for limits, corner warnings and unavailable outputs.

## Uncertainty in Rust

Keep the plain call when the inputs are exact. To include measurement uncertainty, use
`Measured::new(value, std_dev)` for each input and the `_u` form of the call.
`Measured::exact(value)` marks a known constant. Check each output's warning.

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


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

