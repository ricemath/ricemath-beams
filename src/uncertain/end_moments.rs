//! Adapter for the simple span with prescribed end moments (no interior branch, no closed-form extremes).
use super::{
    Context, Measured, UncertainError, UncertainReactions, check_finite, UncertainResponse, finish_reactions,
    finish_response,
};
use crate::{Beam, Float, SimpleEndMoments};

/// A checked measured beam with measured span and end moments.
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeasuredSimpleEndMoments<T> {
    inputs: [Measured<T>; 3],
}

impl<T: Float> SimpleEndMoments<T> {
    /// Constructs a measured beam from the plain constructor's arguments.
    /// # Usage
    /// Supply measured span, left end moment and right end moment, in the plain order.
    /// # Errors
    /// Plain nominal input errors or an invalid standard deviation.
    /// # Examples
    /// ```
    /// use ricemath_beams::{SimpleEndMoments,uncertain::Measured};
    /// let b=SimpleEndMoments::new_u(Measured::exact(8.0_f64),Measured::new(-4.0,0.1)?,Measured::exact(12.0))?;
    /// assert!(b.reactions_u()?.force_a.unwrap().std_dev>0.0);
    /// # Ok::<(),ricemath_beams::uncertain::UncertainError>(())
    /// ```
    /// # See also
    /// The plain constructor `new` and `reactions_propagate`.
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#simpleendmomentsnew_u`.
    /// Source: not complete yet; the function is in docs/missing-citations.txt.
    pub fn new_u(
        span: Measured<T>,
        ma: Measured<T>,
        mb: Measured<T>,
    ) -> Result<MeasuredSimpleEndMoments<T>, UncertainError> {
        let inputs = [span, ma, mb];
        check_finite(&inputs)?;
        Self::new(span.value(), ma.value(), mb.value())?;
        Context::new(inputs.map(|m| m.value()), inputs.map(|m| m.std_dev()), None)?;
        Ok(MeasuredSimpleEndMoments { inputs })
    }
    /// Propagates reactions; arrays are span, ma, mb.
    /// # Usage
    /// Correlation is optional; each standard deviation has the unit of its input.
    /// # Errors
    /// Nominal errors, invalid uncertainty or correlation, or overflow.
    /// # Examples
    /// ```
    /// use ricemath_beams::SimpleEndMoments;
    /// let r=SimpleEndMoments::reactions_propagate([8.0_f64,-4.0,12.0],[0.01;3],None)?;
    /// assert!(r.force_a.unwrap().std_dev>0.0);
    /// # Ok::<(),ricemath_beams::uncertain::UncertainError>(())
    /// ```
    /// # See also
    /// `new_u` for the measured argument form.
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#simpleendmomentsreactions_propagate`.
    /// Source: not complete yet; the function is in docs/missing-citations.txt.
    pub fn reactions_propagate(
        values: [T; 3],
        std_dev: [T; 3],
        correlation: Option<[[T; 3]; 3]>,
    ) -> Result<UncertainReactions<T, 3>, UncertainError> {
        let [l, ma, mb] = values;
        let plain = Self::new(l, ma, mb)?.reactions()?;
        let mut context = Context::new(values, std_dev, correlation)?;
        let [l, ma, mb] = context.jets;
        context.positive("span", l)?;
        let jet = SimpleEndMoments::new(l, ma, mb)?.reactions()?;
        finish_reactions(&context, plain, jet)
    }
    /// Propagates a section response; arrays are span, ma, mb, x, e, i.
    /// # Usage
    /// Every output is available: the formulas have no interior seam.
    /// # Errors
    /// Nominal errors, invalid uncertainty or correlation, or overflow.
    /// # Examples
    /// ```
    /// use ricemath_beams::SimpleEndMoments;
    /// let r=SimpleEndMoments::at_propagate([8.0_f64,-4.0,12.0,2.0,2.0,3.0],[0.01;6],None)?;
    /// assert!(r.moment.is_ok());
    /// # Ok::<(),ricemath_beams::uncertain::UncertainError>(())
    /// ```
    /// # See also
    /// `new_u` and the measured beam's `at_u`.
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#simpleendmomentsat_propagate`.
    /// Source: not complete yet; the function is in docs/missing-citations.txt.
    pub fn at_propagate(
        values: [T; 6],
        std_dev: [T; 6],
        correlation: Option<[[T; 6]; 6]>,
    ) -> Result<UncertainResponse<T, 6>, UncertainError> {
        let [l, ma, mb, x, e, i] = values;
        let plain = Self::new(l, ma, mb)?.at(x, e, i)?;
        let mut context = Context::new(values, std_dev, correlation)?;
        let [l, ma, mb, x, e, i] = context.jets;
        context.positive("span", l)?;
        context.position("x", x, l)?;
        context.positive("e", e)?;
        context.positive("i", i)?;
        let jet = SimpleEndMoments::new(l, ma, mb)?.at(x, e, i)?;
        finish_response(&context, plain, jet)
    }
}

impl<T: Float> MeasuredSimpleEndMoments<T> {
    /// Returns support reactions with independent input uncertainties.
    /// # Usage
    /// Inspect each field's availability and warning.
    /// # Errors
    /// Nonfinite propagation or nominal overflow.
    /// # Examples
    /// ```
    /// use ricemath_beams::{SimpleEndMoments,uncertain::Measured};
    /// let b=SimpleEndMoments::new_u(Measured::exact(8.0_f64),Measured::exact(-4.0),Measured::exact(12.0))?;
    /// assert_eq!(b.reactions_u()?.force_a.unwrap().std_dev,0.0);
    /// # Ok::<(),ricemath_beams::uncertain::UncertainError>(())
    /// ```
    /// # See also
    /// The plain type's `reactions_propagate`.
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#measuredsimpleendmomentsreactions_u`.
    /// Source: not complete yet; the function is in docs/missing-citations.txt.
    pub fn reactions_u(&self) -> Result<UncertainReactions<T, 3>, UncertainError> {
        SimpleEndMoments::reactions_propagate(
            self.inputs.map(|m| m.value()),
            self.inputs.map(|m| m.std_dev()),
            None,
        )
    }
    /// Returns a section response with measured x, e and i.
    /// # Usage
    /// Argument order matches the plain `at`; all inputs are independent.
    /// # Errors
    /// Nominal errors, invalid standard deviation, or overflow.
    /// # Examples
    /// ```
    /// use ricemath_beams::{SimpleEndMoments,uncertain::Measured};
    /// let b=SimpleEndMoments::new_u(Measured::exact(8.0_f64),Measured::exact(-4.0),Measured::exact(12.0))?;
    /// assert!(b.at_u(Measured::exact(2.0),Measured::exact(2.0),Measured::exact(3.0))?.moment.is_ok());
    /// # Ok::<(),ricemath_beams::uncertain::UncertainError>(())
    /// ```
    /// # See also
    /// The plain type's `at_propagate` for correlated inputs.
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#measuredsimpleendmomentsat_u`.
    /// Source: not complete yet; the function is in docs/missing-citations.txt.
    pub fn at_u(
        &self,
        x: Measured<T>,
        e: Measured<T>,
        i: Measured<T>,
    ) -> Result<UncertainResponse<T, 6>, UncertainError> {
        let [l, ma, mb] = self.inputs;
        let inputs = [l, ma, mb, x, e, i];
        check_finite(&inputs)?;
        SimpleEndMoments::at_propagate(inputs.map(|m| m.value()), inputs.map(|m| m.std_dev()), None)
    }
}
