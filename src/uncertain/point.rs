//! Point-load adapters with explicit enumeration of the two section formulas.
use super::{
    Context, Jet, Measured, Unavailable, Uncertain, UncertainError, UncertainExtremes,
    UncertainReactions, UncertainResponse, check_finite, finish_extremes, finish_reactions,
    finish_response,
};
use crate::{Beam, ClosedFormExtremes, Float, Response};

fn at_side(
    simple: bool,
    inputs: &[Jet<6>; 6],
    left: bool,
) -> Result<Response<Jet<6>>, UncertainError> {
    let [l, a, p, x, e, i] = *inputs;
    let c = Jet::constant;
    if !simple {
        let (shear, moment, slope, deflection) = if left {
            (
                p,
                -p * (a - x),
                -(p / e) * (x / i) * (c(2.0) * a - x) / c(2.0),
                -(p / e) * (x / i) * x * (c(3.0) * a - x) / c(6.0),
            )
        } else {
            (
                c(0.0),
                c(0.0),
                -(p / e) * (a / i) * a / c(2.0),
                -(p / e) * (a / i) * a * (c(3.0) * x - a) / c(6.0),
            )
        };
        return Ok(Response {
            shear,
            moment,
            slope,
            deflection,
        });
    }
    let alpha = a / l;
    let beta = (l - a) / l;
    let xi = x / l;
    let xr = (l - x) / l;
    let ab2 = c(2.0) * alpha * beta;
    let (v, m, t, d) = if left {
        let dl = (a - x) / l;
        (
            beta,
            beta * xi,
            -beta * (alpha * (c(1.0) + beta) - c(3.0) * xi * xi) / c(6.0),
            -beta * xi * (dl * (alpha + xi) + ab2) / c(6.0),
        )
    } else {
        let dr = (x - a) / l;
        (
            -alpha,
            alpha * xr,
            alpha * (beta * (c(1.0) + alpha) - c(3.0) * xr * xr) / c(6.0),
            -alpha * xr * (dr * (beta + xr) + ab2) / c(6.0),
        )
    };
    Ok(crate::types::Factors::from_force(p, l, e, i).response(v, m, t, d)?)
}

fn seam_output<T: Float, const N: usize>(
    context: &Context<T, N>,
    nominal: T,
    nominal_jet: Jet<N>,
    alternate: Jet<N>,
    step: f64,
    input: &'static str,
) -> Result<Result<Uncertain<T, N>, Unavailable>, UncertainError> {
    let mut context = *context;
    let u = context.sigma(nominal_jet)?;
    let other = context.sigma(alternate)?;
    let upper = u.max(other);
    if step > 0.01 * upper {
        return Ok(Err(Unavailable::Jump { input }));
    }
    let mut jet = if other > u { alternate } else { nominal_jet };
    if upper > 0.0 {
        jet.gradient = jet.gradient.map(|g| g * ((upper + step) / upper));
    }
    context.warn(input);
    Ok(Ok(context.finish(nominal, jet)?))
}

fn response<T: Float>(
    plain: Response<T>,
    context: &Context<T, 6>,
    simple: bool,
) -> Result<UncertainResponse<T, 6>, UncertainError> {
    let [l, a, p, x, e, i] = context.jets;
    let left = x.value < a.value;
    let jet = at_side(simple, &context.jets, left)?;
    let mut result = finish_response(context, plain, jet)?;
    if context.near(x - a)? {
        let alternate = at_side(simple, &context.jets, !left)?;
        let seam_x = Jet {
            value: a.value,
            ..x
        };
        let inputs = [l, a, p, seam_x, e, i];
        let before = at_side(simple, &inputs, true)?;
        let after = at_side(simple, &inputs, false)?;
        result.shear = seam_output(
            context,
            plain.shear,
            jet.shear,
            alternate.shear,
            (before.shear.value - after.shear.value).abs(),
            "x - a",
        )?;
        result.moment = seam_output(
            context,
            plain.moment,
            jet.moment,
            alternate.moment,
            (before.moment.value - after.moment.value).abs(),
            "x - a",
        )?;
    }
    Ok(result)
}

fn simple_extreme_side(inputs: [Jet<5>; 5], left: bool) -> crate::Extreme<Jet<5>> {
    let [l, a, p, e, i] = inputs;
    let c = Jet::constant;
    let alpha = a / l;
    let beta = (l - a) / l;
    let factors = crate::types::Factors::from_force(p, l, e, i);
    let q = if left {
        (alpha * (c(1.0) + beta) / c(3.0)).sqrt()
    } else {
        (beta * (c(1.0) + alpha) / c(3.0)).sqrt()
    };
    let weight = if left { beta } else { alpha };
    crate::Extreme {
        value: factors.deflection * (-weight * q * q * q / c(3.0)),
        x: if left { l * q } else { l * (c(1.0) - q) },
    }
}

macro_rules! measured_point {
    ($beam:ident,$measured:ident,$length:ident,$simple:expr) => {
        /// A checked beam with measured length, load position, and point force.
        #[must_use]
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct $measured<T> {
            inputs: [Measured<T>; 3],
        }
        impl<T: Float> crate::$beam<T> {
            /// Constructs a measured point-load beam, in plain constructor order.
            /// # Usage
            /// Lengths have the same unit and the force is downward positive.
            /// # Errors
            /// Plain nominal input errors or invalid standard deviations.
            /// # Examples
            /// ```
            /// use ricemath_beams::{SimplePoint,uncertain::Measured};
            /// let b=SimplePoint::new_u(Measured::exact(4.0_f64),Measured::exact(2.0),Measured::new(8.0,0.1)?)?;
            /// assert!(b.reactions_u()?.force_a.unwrap().std_dev>0.0);
            /// # Ok::<(),ricemath_beams::uncertain::UncertainError>(())
            /// ```
            /// # See also
            /// `new` for plain inputs; `reactions_propagate` for correlated inputs.
            pub fn new_u(
                $length: Measured<T>,
                a: Measured<T>,
                p: Measured<T>,
            ) -> Result<$measured<T>, UncertainError> {
                let inputs = [$length, a, p];
                check_finite(&inputs)?;
                Self::new($length.value(), a.value(), p.value())?;
                Context::new(inputs.map(|m| m.value()), inputs.map(|m| m.std_dev()), None)?;
                Ok($measured { inputs })
            }
            /// Propagates reactions; arrays are length, a, p.
            /// # Usage
            /// Correlation is optional; standard deviations use each input's unit.
            /// # Errors
            /// Nominal errors, invalid uncertainty or correlation, or overflow.
            /// # Examples
            /// ```
            /// use ricemath_beams::SimplePoint;
            /// let r=SimplePoint::reactions_propagate([4.0_f64,2.0,8.0],[0.01;3],None)?;
            /// assert!(r.force_a.unwrap().std_dev>0.0);
            /// # Ok::<(),ricemath_beams::uncertain::UncertainError>(())
            /// ```
            /// # See also
            /// `new_u` for measured inputs.
            pub fn reactions_propagate(
                values: [T; 3],
                std_dev: [T; 3],
                correlation: Option<[[T; 3]; 3]>,
            ) -> Result<UncertainReactions<T, 3>, UncertainError> {
                let [l, a, p] = values;
                let plain = Self::new(l, a, p)?.reactions()?;
                let mut context = Context::new(values, std_dev, correlation)?;
                let [l, a, p] = context.jets;
                context.positive(stringify!($length), l)?;
                context.position("a", a, l)?;
                let jet = crate::$beam::new(l, a, p)?.reactions()?;
                finish_reactions(&context, plain, jet)
            }
            /// Propagates a section response; arrays are length, a, p, x, e, i.
            /// # Usage
            /// Near the load, a shear jump is unavailable; continuous fields remain available.
            /// # Errors
            /// Nominal errors, invalid uncertainty or correlation, or overflow.
            /// # Examples
            /// ```
            /// use ricemath_beams::SimplePoint;
            /// let r=SimplePoint::at_propagate([4.0_f64,2.0,8.0,2.0,2.0,3.0],[0.01;6],None)?;
            /// assert!(r.shear.is_err());
            /// assert!(r.deflection.is_ok());
            /// # Ok::<(),ricemath_beams::uncertain::UncertainError>(())
            /// ```
            /// # See also
            /// `new_u` and the measured beam's `at_u`.
            pub fn at_propagate(
                values: [T; 6],
                std_dev: [T; 6],
                correlation: Option<[[T; 6]; 6]>,
            ) -> Result<UncertainResponse<T, 6>, UncertainError> {
                let [l, a, p, x, e, i] = values;
                let plain = Self::new(l, a, p)?.at(x, e, i)?;
                let mut context = Context::new(values, std_dev, correlation)?;
                let [l, a, _, x, e, i] = context.jets;
                context.positive(stringify!($length), l)?;
                context.position("a", a, l)?;
                context.position("x", x, l)?;
                context.positive("e", e)?;
                context.positive("i", i)?;
                response(plain, &context, $simple)
            }
            /// Propagates extrema; arrays are length, a, p, e, i.
            /// # Usage
            /// Signed values and their positions carry separate complete gradients.
            /// # Errors
            /// Nominal errors, invalid uncertainty or correlation, or overflow.
            /// # Examples
            /// ```
            /// use ricemath_beams::SimplePoint;
            /// let r=SimplePoint::extremes_propagate([4.0_f64,2.0,8.0,2.0,3.0],[0.01;5],None)?;
            /// assert!(r.moment.value.is_ok());
            /// # Ok::<(),ricemath_beams::uncertain::UncertainError>(())
            /// ```
            /// # See also
            /// `new_u` and the measured beam's `extremes_u`.
            pub fn extremes_propagate(
                values: [T; 5],
                std_dev: [T; 5],
                correlation: Option<[[T; 5]; 5]>,
            ) -> Result<UncertainExtremes<T, 5>, UncertainError> {
                let [l, a, p, e, i] = values;
                let plain = Self::new(l, a, p)?.extremes(e, i)?;
                let mut context = Context::new(values, std_dev, correlation)?;
                let [l, a, p, e, i] = context.jets;
                context.positive(stringify!($length), l)?;
                context.position("a", a, l)?;
                context.positive("e", e)?;
                context.positive("i", i)?;
                let jet = crate::$beam::new(l, a, p)?.extremes(e, i)?;
                let mut result = finish_extremes(&context, plain, jet)?;
                if $simple && context.near(l - Jet::constant(2.0) * a)? {
                    let before = simple_extreme_side(context.jets, true);
                    let after = simple_extreme_side(context.jets, false);
                    let seam_a = Jet {
                        value: l.value / 2.0,
                        ..a
                    };
                    let seam_inputs = [l, seam_a, p, e, i];
                    let seam_before = simple_extreme_side(seam_inputs, true);
                    let seam_after = simple_extreme_side(seam_inputs, false);

                    result.deflection.value = seam_output(
                        &context,
                        plain.deflection.value,
                        before.value,
                        after.value,
                        (seam_before.value.value - seam_after.value.value).abs(),
                        "span - 2 a",
                    )?;
                    result.deflection.x = seam_output(
                        &context,
                        plain.deflection.x,
                        before.x,
                        after.x,
                        (seam_before.x.value - seam_after.x.value).abs(),
                        "span - 2 a",
                    )?;
                }
                Ok(result)
            }
        }
        impl<T: Float> $measured<T> {
            /// Returns support reactions with independent input uncertainties.
            /// # Usage
            /// Inspect each field's availability and warning.
            /// # Errors
            /// Nonfinite propagation or nominal overflow.
            /// # Examples
            /// ```
            /// use ricemath_beams::{SimplePoint,uncertain::Measured};
            /// let b=SimplePoint::new_u(Measured::exact(4.0_f64),Measured::exact(2.0),Measured::exact(8.0))?;
            /// assert_eq!(b.reactions_u()?.force_a.unwrap().std_dev,0.0);
            /// # Ok::<(),ricemath_beams::uncertain::UncertainError>(())
            /// ```
            /// # See also
            /// The plain type's `reactions_propagate`.
            pub fn reactions_u(&self) -> Result<UncertainReactions<T, 3>, UncertainError> {
                crate::$beam::reactions_propagate(
                    self.inputs.map(|m| m.value()),
                    self.inputs.map(|m| m.std_dev()),
                    None,
                )
            }
            /// Returns a section response with measured x, e, and i.
            /// # Usage
            /// Argument order matches the plain `at`; all inputs are independent.
            /// # Errors
            /// Nominal errors, invalid standard deviation, or overflow.
            /// # Examples
            /// ```
            /// use ricemath_beams::{SimplePoint,uncertain::Measured};
            /// let b=SimplePoint::new_u(Measured::exact(4.0_f64),Measured::exact(2.0),Measured::exact(8.0))?;
            /// assert!(b.at_u(Measured::exact(1.0),Measured::exact(2.0),Measured::exact(3.0))?.moment.is_ok());
            /// # Ok::<(),ricemath_beams::uncertain::UncertainError>(())
            /// ```
            /// # See also
            /// The plain type's `at_propagate` for correlated inputs.
            pub fn at_u(
                &self,
                x: Measured<T>,
                e: Measured<T>,
                i: Measured<T>,
            ) -> Result<UncertainResponse<T, 6>, UncertainError> {
                let [l, a, p] = self.inputs;
                let inputs = [l, a, p, x, e, i];
                check_finite(&inputs)?;
                crate::$beam::at_propagate(
                    inputs.map(|m| m.value()),
                    inputs.map(|m| m.std_dev()),
                    None,
                )
            }
            /// Returns extreme values and positions with measured e and i.
            /// # Usage
            /// Argument order matches the plain `extremes`; all inputs are independent.
            /// # Errors
            /// Nominal errors, invalid standard deviation, or overflow.
            /// # Examples
            /// ```
            /// use ricemath_beams::{SimplePoint,uncertain::Measured};
            /// let b=SimplePoint::new_u(Measured::exact(4.0_f64),Measured::exact(2.0),Measured::exact(8.0))?;
            /// assert!(b.extremes_u(Measured::exact(2.0),Measured::exact(3.0))?.moment.value.is_ok());
            /// # Ok::<(),ricemath_beams::uncertain::UncertainError>(())
            /// ```
            /// # See also
            /// The plain type's `extremes_propagate` for correlated inputs.
            pub fn extremes_u(
                &self,
                e: Measured<T>,
                i: Measured<T>,
            ) -> Result<UncertainExtremes<T, 5>, UncertainError> {
                let [l, a, p] = self.inputs;
                let inputs = [l, a, p, e, i];
                check_finite(&inputs)?;
                crate::$beam::extremes_propagate(
                    inputs.map(|m| m.value()),
                    inputs.map(|m| m.std_dev()),
                    None,
                )
            }
        }
    };
}
measured_point!(SimplePoint, MeasuredSimplePoint, span, true);
measured_point!(CantileverPoint, MeasuredCantileverPoint, length, false);
