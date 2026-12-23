# ricemathbeams for R

Use consistent units for all inputs. Positive forces act downward.

```r
library(ricemathbeams)
influence_reaction_a(4, 2)
reactions(simple_uniform(6, 10))
```

## Numbers with uncertainty

Plain calls do not change. For an S3 class `uncertain`, supply one measurement in place
of a number. No new package is required by this binding. If your measurement package
provides `uncertain(value, std_dev)`, the calls are side by side:

```r
plain <- influence_reaction_a(4, 2)
measured <- influence_reaction_a(4, uncertain(2, 0.01))
```

The class supplies arithmetic and `nominal` and `std_dev` fields, or the accessors
`nominal.uncertain` and `std_dev.uncertain`. A covariance function
`covariance.uncertain(a, b)` supplies input correlations. Shared objects remain linked
through later calls and arithmetic. The binding has no new Imports entry.

The C propagation forms cover the six influence functions and the supported beam
reactions, section responses and closed-form extremes. Supported kinds are simple
point, uniform, triangular and end moments (end moments have no uncertain extremes);
cantilever point, uniform, triangular and end couple; fixed uniform; and propped uniform.
An unsupported kind gives the C error naming `kind`. Batch arrays require plain numbers.

A `near_limit` warning condition names the input whose two-standard-deviation interval
reaches a limit or corner. A nominal outside its range is an error. A negative or
nonfinite standard deviation is an error naming `std_dev`. A jump makes its field `NA`
and adds its reason to `result$unavailable`, shown by printing the result. Other fields
keep their values. A scalar jump, or no remaining output, is an error. Zero standard
deviation is exact; the standard deviation has the unit of its input.

See [Numbers with an uncertainty](https://github.com/ricemath/ricemath-beams/blob/main/docs/guide/numbers-with-an-uncertainty.md) for plain and uncertain calls,
`near_limit` warnings, unavailable outputs and correlated inputs.
