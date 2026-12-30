# Optional uncertainty API

Status: implemented shared primitives; beam coverage is explicitly partial.
Row: BEAMS-UNCERTAIN-02-RUST-U-FUNCTIONS.

`src/uncertain.rs` specifies and implements `Measured<T>`, `Uncertain<T,N>`,
`UncertainError`, `Warning`, `Unavailable`, `UncertainReactions<T,N>`,
`UncertainResponse<T,N>`, `UncertainExtreme<T,N>` and `UncertainExtremes<T,N>`.
Measured beam types and methods are specified in each beam's YAML `uncertainty` section.
The six influence functions each have a specification for `_u` and `_propagate`.

`Measured::new(value,std_dev)` rejects negative or nonfinite standard deviation by
name `std_dev`, and rejects nonfinite values by name `value`. `exact` supplies zero
standard deviation. All calls revalidate deviations, including directly constructed
public fields. Nominal input errors use the plain function's input order and error.
No plain error variant, function body, or arithmetic expression is changed.

Each available output includes value, standard deviation, warning, and complete
partial derivatives. Values come directly from the corresponding plain call. This
holds for f32 and f64, including signed zeros. Derivatives and covariance arithmetic
use f64, with one final conversion for f32. Results and composite results are must-use.
`Display` of an available output includes its warning. `Warning::contains` inspects
named limits and branch quantities. Composite fields report availability individually.
A scalar jump is `UncertainError::Jump`; an unavailable field is `Unavailable::Jump`.

Variance is g^T D r D g, D the diagonal of input standard deviations. Correlation
is identity if absent. Validation requires finite symmetric entries in [-1,1] and
exactly unit diagonal. A Cholesky factor handles singular PSD matrices; its residual
roundoff allowance is 64 f64 eps. The norm uses scaled accumulation, avoiding direct
squaring overflow and underflow. Perfectly linked cancellation is tested. A nonfinite
representable gradient or deviation returns `UncertainError::NonFinite`.

A limit warning checks nominal distance against twice the standard deviation of the
quantity defining that boundary, including correlated differences such as span-x.
Exact inputs do not cause a seam warning. Point-load and moment influence corners
compare complete gradients of both sides using the same correlation. Runtime step is
evaluated at the seam. If s > 0.01 u, that field is unavailable. Otherwise its gradient
is the full selected side scaled by (u+s)/u, and its deviation is u+s. The remaining
continuous response fields retain their nominal gradient and value. SimplePoint's
symmetric deflection-form switch is also enumerated; its runtime seam step is checked.
The private Float implementation is used only where branches are explicitly covered.

Validation:

- O: tools/oracle/uncertain_reference.py, independent mpmath at 50 digits, replayed by
  tests/uncertain.rs and tests/uncertain_beams.rs from generated data. Nonzero derivatives
  and deviations use relative tolerance 1e-9. Beam derivatives near a zero also allow
  64 f64 eps times the largest gradient component: cancellation in dimensionless
  formulas can leave a roundoff residual at a mathematically zero derivative, for
  example FixedUniform moment's span derivative at x=span/3. This floor is stated in
  the generated header and does not change a plain fixture or its tolerances.
- S: nominal values are bit-equal to the plain calls; those calls retain the existing
  exact integration fixture checks through tests/common/mod.rs. No independent
  exact-integration gradient route is claimed.
- P: exact-input zero deviation; f32/f64 nominal bits; correlation rejection and singular
  cancellation; input limits and named warnings; both-side moment corners and shear
  jumps; fixed-seed Monte Carlo checks for five influence functions, one correlated.

Still required: SimplePartialUniform, SimpleCouple, SimpleEndMoments,
CantileverPartialUniform, FixedPoint, ProppedPoint, OverhangPoint, OverhangUniform;
all their seam combinations, extrema candidate switches, and reference coverage.
The performance criterion needs a controlled baseline comparison before the complete
row can be closed. This document does not change the work packet or task plan.
