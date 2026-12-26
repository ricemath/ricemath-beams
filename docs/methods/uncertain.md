# Methods: uncertain inputs (src/uncertain.rs, src/uncertain/end_moments.rs)

## Measured::new

### Definition

Builds a measured input: a `value` and a standard deviation `std_dev`. It checks the standard deviation
(`check_std_dev`) and that `value` is finite; then stores both. Errors: `UncertainError::InvalidInput`
naming `"value"` or the standard deviation.

## Measured::exact

### Definition

Builds an input with `std_dev = 0` and the given value. It does no check; the function that receives it checks
the nominal range.

## Warning::contains

### Definition

Answers `true` when the input name is among the names stored in the warning (`names`), else `false`.

## SimpleEndMoments::new_u

What the code does: build the plain `SimpleEndMoments` from the three values to check them (span, `ma`, `mb`);
make an uncertainty `Context` from the values and standard deviations to check them; store the three inputs.

Source: first-order propagation with jets (value plus partial derivatives); no source was read for this
crate and no derivation is written here yet.

## SimpleEndMoments::reactions_propagate

What the code does: calculate the plain reactions; make a `Context` of jets of the three values with the
standard deviations and the optional correlation; check the span is positive; repeat the calculation with jets
and give the result to `finish_reactions`, which forms the propagated uncertainty.

Source and status: as for `SimpleEndMoments::new_u`.

## SimpleEndMoments::at_propagate

What the code does: as `reactions_propagate`, for six inputs (span, `ma`, `mb`, `x`, `e`, `i`); the checks are
span positive, `x` in the span, `e` and `i` positive; the jet result goes to `finish_response`.

Source and status: as for `SimpleEndMoments::new_u`.

## MeasuredSimpleEndMoments::reactions_u

What the code does: call `SimpleEndMoments::reactions_propagate` with the stored values, the stored standard
deviations and no correlation (independent inputs).

Source and status: as for `SimpleEndMoments::new_u`.

## MeasuredSimpleEndMoments::at_u

What the code does: as `reactions_u`, with `at_propagate` and the three stored inputs plus `x`, `e` and `i`.

Source and status: as for `SimpleEndMoments::new_u`.
