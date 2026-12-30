//! Adapters for beam formulas with no interior branch or candidate switch.
use super::{
    Context, Measured, UncertainError, UncertainExtremes, UncertainReactions, UncertainResponse,
    check_finite, finish_extremes, finish_reactions, finish_response,
};
use crate::{Beam, ClosedFormExtremes, Float};

macro_rules! measured_smooth {
    ($beam:ident, $measured:ident, $length:ident, $load:ident) => {
        /// A checked measured beam; constructor argument order matches the plain beam.
        #[must_use]
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct $measured<T> {
            inputs: [Measured<T>; 2],
        }
        impl<T: Float> crate::$beam<T> {
            /// Constructs a measured beam from the plain constructor's arguments.
            /// # Usage
            /// Supply a measured length and load in consistent units.
            /// # Errors
            /// Nominal input errors or a negative or nonfinite standard deviation.
            /// # Examples
            /// ```
            /// use ricemath_beams::{SimpleUniform,uncertain::Measured};
            /// let beam = SimpleUniform::new_u(Measured::exact(4.0_f64),Measured::new(2.0,0.1)?)?;
            /// assert!(beam.reactions_u()?.force_a.unwrap().std_dev > 0.0);
            /// # Ok::<(), ricemath_beams::uncertain::UncertainError>(())
            /// ```
            /// # See also
            /// The plain constructor `new` and the measured beam methods.
            pub fn new_u(
                $length: Measured<T>,
                $load: Measured<T>,
            ) -> Result<$measured<T>, UncertainError> {
                check_finite(&[$length, $load])?;
                Self::new($length.value(), $load.value())?;
                Context::new(
                    [$length.value(), $load.value()],
                    [$length.std_dev(), $load.std_dev()],
                    None,
                )?;
                Ok($measured {
                    inputs: [$length, $load],
                })
            }
            /// Propagates reactions; arrays follow the plain constructor's argument order.
            /// # Usage
            /// Use `None` for independent inputs, or provide a checked correlation matrix.
            /// # Errors
            /// Nominal errors, invalid standard deviation or correlation, nonfinite propagation.
            /// # Examples
            /// ```
            /// use ricemath_beams::SimpleUniform;
            /// let r = SimpleUniform::reactions_propagate([4.0_f64,2.0],[0.01,0.1],None)?;
            /// assert!(r.force_a.unwrap().std_dev > 0.0);
            /// # Ok::<(), ricemath_beams::uncertain::UncertainError>(())
            /// ```
            /// # See also
            /// `new_u` for the measured argument form.
            pub fn reactions_propagate(
                values: [T; 2],
                std_dev: [T; 2],
                correlation: Option<[[T; 2]; 2]>,
            ) -> Result<UncertainReactions<T, 2>, UncertainError> {
                let [l, w] = values;
                let plain = Self::new(l, w)?.reactions()?;
                let mut context = Context::new(values, std_dev, correlation)?;
                let [l, w] = context.jets;
                context.positive(stringify!($length), l)?;
                let jet = crate::$beam::new(l, w)?.reactions()?;
                finish_reactions(&context, plain, jet)
            }
            /// Propagates a section response; array order is constructor arguments, x, e, i.
            /// # Usage
            /// Uncertainty arithmetic uses f64; the nominal value uses the plain type.
            /// # Errors
            /// Nominal errors, invalid standard deviation or correlation, nonfinite propagation.
            /// # Examples
            /// ```
            /// use ricemath_beams::SimpleUniform;
            /// let r = SimpleUniform::at_propagate([4.0_f64,2.0,1.0,2.0,3.0],[0.01;5],None)?;
            /// assert!(r.deflection.unwrap().std_dev > 0.0);
            /// # Ok::<(), ricemath_beams::uncertain::UncertainError>(())
            /// ```
            /// # See also
            /// `new_u` for the measured argument form.
            pub fn at_propagate(
                values: [T; 5],
                std_dev: [T; 5],
                correlation: Option<[[T; 5]; 5]>,
            ) -> Result<UncertainResponse<T, 5>, UncertainError> {
                let [l, w, x, e, i] = values;
                let plain = Self::new(l, w)?.at(x, e, i)?;
                let mut context = Context::new(values, std_dev, correlation)?;
                let [l, w, x, e, i] = context.jets;
                context.positive(stringify!($length), l)?;
                context.position("x", x, l)?;
                context.positive("e", e)?;
                context.positive("i", i)?;
                let jet = if stringify!($beam) == "CantileverEndCouple" {
                    // Cancel length analytically before differentiating: at a fixed section
                    // an end couple's slope and deflection do not depend on beam length.
                    let slope = -(w / e) * (x / i);
                    crate::Response {
                        shear: super::Jet::constant(0.0),
                        moment: -w,
                        slope,
                        deflection: slope * x / super::Jet::constant(2.0),
                    }
                } else {
                    crate::$beam::new(l, w)?.at(x, e, i)?
                };
                finish_response(&context, plain, jet)
            }
            /// Propagates exact-form extrema; array order is constructor arguments, e, i.
            /// # Usage
            /// Positions and values carry their complete gradients independently.
            /// # Errors
            /// Nominal errors, invalid standard deviation or correlation, nonfinite propagation.
            /// # Examples
            /// ```
            /// use ricemath_beams::SimpleUniform;
            /// let r = SimpleUniform::extremes_propagate([4.0_f64,2.0,2.0,3.0],[0.01;4],None)?;
            /// assert!(r.deflection.value.unwrap().std_dev > 0.0);
            /// # Ok::<(), ricemath_beams::uncertain::UncertainError>(())
            /// ```
            /// # See also
            /// `new_u` for the measured argument form.
            pub fn extremes_propagate(
                values: [T; 4],
                std_dev: [T; 4],
                correlation: Option<[[T; 4]; 4]>,
            ) -> Result<UncertainExtremes<T, 4>, UncertainError> {
                let [l, w, e, i] = values;
                let plain = Self::new(l, w)?.extremes(e, i)?;
                let mut context = Context::new(values, std_dev, correlation)?;
                let [l, w, e, i] = context.jets;
                context.positive(stringify!($length), l)?;
                context.positive("e", e)?;
                context.positive("i", i)?;
                let jet = crate::$beam::new(l, w)?.extremes(e, i)?;
                finish_extremes(&context, plain, jet)
            }
        }
        impl<T: Float> $measured<T> {
            /// Propagates independent uncertainties in the support reactions.
            /// # Usage
            /// Inspect availability and warnings of each field.
            /// # Errors
            /// Nonfinite propagation or nominal overflow.
            /// # Examples
            /// ```
            /// use ricemath_beams::{SimpleUniform,uncertain::Measured};
            /// let b = SimpleUniform::new_u(Measured::exact(4.0_f64),Measured::exact(2.0))?;
            /// assert_eq!(b.reactions_u()?.force_a.unwrap().std_dev,0.0);
            /// # Ok::<(), ricemath_beams::uncertain::UncertainError>(())
            /// ```
            /// # See also
            /// The beam's `reactions_propagate` for correlated inputs.
            pub fn reactions_u(&self) -> Result<UncertainReactions<T, 2>, UncertainError> {
                crate::$beam::reactions_propagate(
                    self.inputs.map(|m| m.value()),
                    self.inputs.map(|m| m.std_dev()),
                    None,
                )
            }
            /// Propagates a response with measured x, e and i, in plain call order.
            /// # Usage
            /// All inputs are independent; inspect every output's warning.
            /// # Errors
            /// Nominal input errors, invalid standard deviation, nonfinite propagation.
            /// # Examples
            /// ```
            /// use ricemath_beams::{SimpleUniform,uncertain::Measured};
            /// let b = SimpleUniform::new_u(Measured::exact(4.0_f64),Measured::exact(2.0))?;
            /// let r = b.at_u(Measured::exact(1.0),Measured::exact(2.0),Measured::exact(3.0))?;
            /// assert_eq!(r.deflection.unwrap().std_dev,0.0);
            /// # Ok::<(), ricemath_beams::uncertain::UncertainError>(())
            /// ```
            /// # See also
            /// The beam's `at_propagate` for correlated inputs.
            pub fn at_u(
                &self,
                x: Measured<T>,
                e: Measured<T>,
                i: Measured<T>,
            ) -> Result<UncertainResponse<T, 5>, UncertainError> {
                let [l, w] = self.inputs;
                let inputs = [l, w, x, e, i];
                check_finite(&inputs)?;
                crate::$beam::at_propagate(
                    inputs.map(|m| m.value()),
                    inputs.map(|m| m.std_dev()),
                    None,
                )
            }
            /// Propagates extreme values and positions with measured e and i.
            /// # Usage
            /// Inputs are independent and follow the plain method's order.
            /// # Errors
            /// Nominal errors, invalid standard deviation, nonfinite propagation.
            /// # Examples
            /// ```
            /// use ricemath_beams::{SimpleUniform,uncertain::Measured};
            /// let b = SimpleUniform::new_u(Measured::exact(4.0_f64),Measured::exact(2.0))?;
            /// let r = b.extremes_u(Measured::exact(2.0),Measured::exact(3.0))?;
            /// assert_eq!(r.deflection.value.unwrap().std_dev,0.0);
            /// # Ok::<(), ricemath_beams::uncertain::UncertainError>(())
            /// ```
            /// # See also
            /// The beam's `extremes_propagate` for correlated inputs.
            pub fn extremes_u(
                &self,
                e: Measured<T>,
                i: Measured<T>,
            ) -> Result<UncertainExtremes<T, 4>, UncertainError> {
                let [l, w] = self.inputs;
                let inputs = [l, w, e, i];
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
measured_smooth!(SimpleUniform, MeasuredSimpleUniform, span, w);
measured_smooth!(SimpleTriangular, MeasuredSimpleTriangular, span, w);
measured_smooth!(CantileverUniform, MeasuredCantileverUniform, length, w);
measured_smooth!(
    CantileverTriangular,
    MeasuredCantileverTriangular,
    length,
    w
);
measured_smooth!(CantileverEndCouple, MeasuredCantileverEndCouple, length, m);
measured_smooth!(FixedUniform, MeasuredFixedUniform, span, w);
measured_smooth!(ProppedUniform, MeasuredProppedUniform, span, w);
