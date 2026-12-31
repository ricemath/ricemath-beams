//! Influence lines of a simply supported span: the two reactions, the shear at a section and the
//! moment, deflection and slope at a section, for a unit downward force at `load_x`.
//!
//! The supports are at `x = 0` (A) and `x = span` (B). A support force is positive upward. The
//! shear follows sign rule S4 of `PLAN.md`: a force at the section counts, so the shear is the
//! value on the right side of that force. A positive moment sags.

use crate::float::Float;
use crate::input::{Error, check_position, check_positive, value};

/// Influence value of the upward force of support A (`x = 0`) for a unit force at `load_x`.
/// Multiply the result by the real force to get the force of the left support.
///
/// `(span - load_x) / span`. A support force is positive upward (sign rule S3).
///
/// # Usage
/// For the left support of a simple span; for the right one use [`influence_reaction_b`].
/// `span > 0` and `0 <= load_x <= span`, in one length unit, `load_x` from support A. The result
/// is per unit force: multiply it by the force.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"span"` is not finite or not greater than 0; `"load_x"` is not
/// finite or not in `0 <= load_x <= span`. [`Error::NoValue`]: the result is not finite (I7).
///
/// # Examples
/// ```
/// use ricemath_beams::influence_reaction_a;
/// // A unit force at midspan: support A carries one half.
/// assert_eq!(influence_reaction_a(4.0_f64, 2.0)?, 0.5);
/// # Ok::<(), ricemath_beams::Error>(())
/// ```
///
/// # How it fits
/// This is one [influence line](https://en.wikipedia.org/wiki/Influence_line): what a unit force
/// does at one place when it stands at each position. The right support is
/// [`influence_reaction_b`]; the two values add up to 1.
///
/// # See also
/// - [`influence_reaction_b`]: the other support.
/// - [`influence_shear`]: shear at a section.
///
/// # References
///
/// Method: `docs/methods/influence.md#influence_reaction_a`.
/// Source: derived in this repository, see the method section.
pub fn influence_reaction_a<T: Float>(span: T, load_x: T) -> Result<T, Error> {
    check_positive("span", span)?;
    check_position("load_x", load_x, span)?;
    value((span - load_x) / span)
}

/// Influence value of the upward force of support B (`x = span`) for a unit force at `load_x`.
/// Multiply the result by the real force to get the force of the right support.
///
/// `load_x / span`. A support force is positive upward (sign rule S3).
///
/// # Usage
/// For the right support of a simple span; for the left one use [`influence_reaction_a`].
/// `span > 0` and `0 <= load_x <= span`, in one length unit, `load_x` from support A (not from
/// B). The result is per unit force: multiply it by the force.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"span"` is not finite or not greater than 0; `"load_x"` is not
/// finite or not in `0 <= load_x <= span`. [`Error::NoValue`]: the result is not finite (I7).
///
/// # Examples
/// ```
/// use ricemath_beams::influence_reaction_b;
/// // A unit force at midspan: support B carries one half.
/// assert_eq!(influence_reaction_b(4.0_f64, 2.0)?, 0.5);
/// # Ok::<(), ricemath_beams::Error>(())
/// ```
///
/// # How it fits
/// This is one [influence line](https://en.wikipedia.org/wiki/Influence_line): what a unit force
/// does at one place when it stands at each position. The left support is [`influence_reaction_a`];
/// the two values add up to 1.
///
/// # See also
/// - [`influence_reaction_a`]: the other support.
/// - [`influence_moment`]: moment at a section.
///
/// # References
///
/// Method: `docs/methods/influence.md#influence_reaction_b`.
/// Source: derived in this repository, see the method section.
pub fn influence_reaction_b<T: Float>(span: T, load_x: T) -> Result<T, Error> {
    check_positive("span", span)?;
    check_position("load_x", load_x, span)?;
    value(load_x / span)
}

/// Influence value of the shear at `section` for a unit downward force at `load_x`.
/// Multiply the result by the real force to get the shear at the section.
///
/// `load_x <= section`: `-(load_x / span)`; otherwise `(span - load_x) / span`. Sign rule S4:
/// the force at the section counts, so the shear there is the value on the right side.
///
/// # Usage
/// For the shear influence line; for the moment use [`influence_moment`]. `span > 0`;
/// `section` and `load_x` are in `0..=span`, in one length unit, from support A. The order is
/// `section`, then `load_x`: do not swap them. The result is per unit force.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"span"` is not finite or not greater than 0; `"section"` or
/// `"load_x"` is not finite or not in `0` to `span`. [`Error::NoValue`]: the result is not
/// finite (I7).
///
/// # Examples
/// ```
/// use ricemath_beams::influence_shear;
/// // The unit force is at the section, so the shear is the right-side value.
/// assert_eq!(influence_shear(4.0_f64, 2.0, 2.0)?, -0.5);
/// # Ok::<(), ricemath_beams::Error>(())
/// ```
///
/// # How it fits
/// This is the [influence line](https://en.wikipedia.org/wiki/Influence_line) of the shear force.
/// The batch form for many inputs is [`crate::influence_shear_batch`].
///
/// # See also
/// - [`influence_moment`]: moment at the same section.
/// - [`influence_reaction_a`]: support force.
///
/// # References
///
/// Method: `docs/methods/influence.md#influence_shear`.
/// Source: derived in this repository, see the method section.
pub fn influence_shear<T: Float>(span: T, section: T, load_x: T) -> Result<T, Error> {
    check_positive("span", span)?;
    check_position("section", section, span)?;
    check_position("load_x", load_x, span)?;
    let v = if load_x <= section {
        -(load_x / span)
    } else {
        (span - load_x) / span
    };
    value(v)
}

/// Influence value of the sagging moment at `section` for a unit downward force at `load_x`.
/// Multiply the result by the real force to get the bending moment at the section.
///
/// `load_x <= section`: `load_x * ((span - section) / span)`; otherwise
/// `section * ((span - load_x) / span)`. A positive moment sags (sign rule S5).
///
/// # Usage
/// For the moment influence line of one unit force; for a train of axles use
/// [`moving_max_moment_at`](crate::moving_max_moment_at). `span > 0`; `section` and `load_x`
/// are in `0..=span`, from support A. The result is a length (moment per unit force).
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"span"` is not finite or not greater than 0; `"section"` or
/// `"load_x"` is not finite or not in `0` to `span`. [`Error::NoValue`]: the result is not
/// finite (I7).
///
/// # Examples
/// ```
/// use ricemath_beams::influence_moment;
/// // A unit force at midspan: the moment there is `span / 4`.
/// assert_eq!(influence_moment(4.0_f64, 2.0, 2.0)?, 1.0);
/// # Ok::<(), ricemath_beams::Error>(())
/// ```
///
/// # How it fits
/// This is the [influence line](https://en.wikipedia.org/wiki/Influence_line) of the bending
/// moment. A train of [axle](https://en.wikipedia.org/wiki/Axle) forces uses it in
/// [`crate::moving_max_moment_at`]. The batch form for many inputs is [`crate::influence_moment_batch`].
///
/// # See also
/// - [`influence_shear`]: shear at the same section.
/// - [`moving_max_moment_at`](crate::moving_max_moment_at): axle train, largest at a section.
/// - [`SimplePoint`](crate::SimplePoint): the full response to a point force.
///
/// # References
///
/// Method: `docs/methods/influence.md#influence_moment`.
/// Source: derived in this repository, see the method section.
pub fn influence_moment<T: Float>(span: T, section: T, load_x: T) -> Result<T, Error> {
    check_positive("span", span)?;
    check_position("section", section, span)?;
    check_position("load_x", load_x, span)?;
    let v = if load_x <= section {
        load_x * ((span - section) / span)
    } else {
        section * ((span - load_x) / span)
    };
    value(v)
}

/// Influence value of upward deflection at `section` for a unit downward force at `load_x`.
/// Uses the `SimplePoint` product form; positive deflection is upward (S6).
/// # Usage
/// `span`, `e` and `i` are finite and positive; `section` and `load_x` are in `0..=span`,
/// measured from support A. Use consistent units. Multiply the result by the force.
/// # Errors
/// [`Error::InvalidInput`]: invalid `span`, `section`, `load_x`, `e` or `i`, checked in
/// argument order. [`Error::NoValue`]: the result is not finite (I7).
/// # Examples
/// ```
/// use ricemath_beams::influence::influence_deflection;
/// assert!(influence_deflection(4.0_f64, 2.0, 2.0, 1.0, 1.0)? < 0.0);
/// # Ok::<(), ricemath_beams::Error>(())
/// ```
/// # See also
/// [`influence_slope`] for the derivative with respect to the section position.
///
/// # References
///
/// Method: `docs/methods/influence.md#influence_deflection`.
/// Source: not complete yet; the function is in docs/missing-citations.txt.
pub fn influence_deflection<T: Float>(
    span: T,
    section: T,
    load_x: T,
    e: T,
    i: T,
) -> Result<T, Error> {
    let (alpha, beta, xi, distance) = ratios(span, section, load_x, e, i)?;
    let shape =
        -alpha * xi * (distance * (beta + xi) + T::from_f64(2.0) * alpha * beta) / T::from_f64(6.0);
    value(((span / e) * (span / i) * span) * shape)
}

/// Influence value of slope at `section` for a unit downward force at `load_x`.
/// Slope is the derivative of upward deflection, positive counterclockwise (S7).
/// # Usage
/// `span`, `e` and `i` are finite and positive; `section` and `load_x` are in `0..=span`,
/// measured from support A. Use consistent units. Multiply the result by the force.
/// # Errors
/// [`Error::InvalidInput`]: invalid `span`, `section`, `load_x`, `e` or `i`, checked in
/// argument order. [`Error::NoValue`]: the result is not finite (I7).
/// # Examples
/// ```
/// use ricemath_beams::influence::influence_slope;
/// assert_eq!(influence_slope(4.0_f64, 2.0, 2.0, 1.0, 1.0)?, 0.0);
/// # Ok::<(), ricemath_beams::Error>(())
/// ```
/// # See also
/// [`influence_deflection`] for displacement; [`influence_moment`] for bending moment.
///
/// # References
///
/// Method: `docs/methods/influence.md#influence_slope`.
/// Source: not complete yet; the function is in docs/missing-citations.txt.
pub fn influence_slope<T: Float>(span: T, section: T, load_x: T, e: T, i: T) -> Result<T, Error> {
    let (alpha, beta, xi, _) = ratios(span, section, load_x, e, i)?;
    let shape = alpha * (beta * (T::ONE + alpha) - T::from_f64(3.0) * xi * xi) / T::from_f64(6.0);
    let sign = if section < load_x { -T::ONE } else { T::ONE };
    value(((span / e) * (span / i)) * (sign * shape))
}

fn ratios<T: Float>(l: T, x: T, a: T, e: T, i: T) -> Result<(T, T, T, T), Error> {
    check_positive("span", l)?;
    check_position("section", x, l)?;
    check_position("load_x", a, l)?;
    check_positive("e", e)?;
    check_positive("i", i)?;
    let (alpha, beta) = (a / l, (l - a) / l);
    if x < a {
        Ok((beta, alpha, x / l, (a - x) / l))
    } else {
        Ok((alpha, beta, (l - x) / l, (x - a) / l))
    }
}

pub use uncertainty::{
    influence_deflection_propagate, influence_deflection_u, influence_moment_propagate,
    influence_moment_u, influence_reaction_a_propagate, influence_reaction_a_u,
    influence_reaction_b_propagate, influence_reaction_b_u, influence_shear_propagate,
    influence_shear_u, influence_slope_propagate, influence_slope_u,
};

// Keep the opt-in implementation separate from the plain influence functions.
// Re-exports preserve the public paths used by callers.
mod uncertainty {
    use super::{
        influence_deflection, influence_moment, influence_reaction_a, influence_reaction_b,
        influence_shear, influence_slope,
    };
    use crate::float::Float;
    use crate::uncertain::{Context, Jet, Measured, Uncertain, UncertainError, check_finite};

    #[derive(Clone, Copy)]
    enum InfluenceQuantity {
        ReactionA,
        ReactionB,
        Shear,
        Moment,
        Deflection,
        Slope,
    }

    fn influence_jet<const N: usize>(
        kind: InfluenceQuantity,
        inputs: [Jet<N>; 5],
        left: bool,
    ) -> Jet<N> {
        let [l, x, a, e, i] = inputs;
        let one = Jet::constant(1.0);
        let two = Jet::constant(2.0);
        let three = Jet::constant(3.0);
        let six = Jet::constant(6.0);
        match kind {
            InfluenceQuantity::ReactionA => (l - a) / l,
            InfluenceQuantity::ReactionB => a / l,
            InfluenceQuantity::Shear => {
                if left {
                    -a / l
                } else {
                    (l - a) / l
                }
            }
            InfluenceQuantity::Moment => {
                if left {
                    a * ((l - x) / l)
                } else {
                    x * ((l - a) / l)
                }
            }
            InfluenceQuantity::Deflection | InfluenceQuantity::Slope => {
                let (alpha, beta, xi, distance) = if left {
                    (a / l, (l - a) / l, (l - x) / l, (x - a) / l)
                } else {
                    ((l - a) / l, a / l, x / l, (a - x) / l)
                };
                let factor = (l / e) * (l / i);
                if matches!(kind, InfluenceQuantity::Deflection) {
                    factor * l * (-alpha * xi * (distance * (beta + xi) + two * alpha * beta) / six)
                } else {
                    let shape = alpha * (beta * (one + alpha) - three * xi * xi) / six;
                    factor * if left { shape } else { -shape }
                }
            }
        }
    }

    fn uncertain_section<T: Float, const N: usize>(
        nominal: T,
        mut context: Context<T, N>,
        inputs: [Jet<N>; 5],
        kind: InfluenceQuantity,
    ) -> Result<Uncertain<T, N>, UncertainError> {
        let [l, x, a, e, i] = inputs;
        context.positive("span", l)?;
        context.position("section", x, l)?;
        context.position("load_x", a, l)?;
        context.positive("e", e)?;
        context.positive("i", i)?;
        let left = a.value <= x.value;
        let mut jet = influence_jet(kind, inputs, left);
        if matches!(kind, InfluenceQuantity::Shear | InfluenceQuantity::Moment)
            && context.near(a - x)?
        {
            let alternate = influence_jet(kind, inputs, !left);
            let sigma = context.sigma(jet)?;
            let other_sigma = context.sigma(alternate)?;
            // Evaluate the step at the common seam, retaining a complete gradient of each side.
            let seam_a = Jet {
                value: x.value,
                ..a
            };
            let seam_inputs = [l, x, seam_a, e, i];
            let step = (influence_jet(kind, seam_inputs, true).value
                - influence_jet(kind, seam_inputs, false).value)
                .abs();
            let upper = sigma.max(other_sigma);
            if step > 0.01 * upper {
                return Err(UncertainError::Jump {
                    input: "load_x - section",
                });
            }
            if other_sigma > sigma {
                jet = alternate;
            }
            if upper > 0.0 {
                jet.gradient = jet.gradient.map(|d| d * ((upper + step) / upper));
            }
            context.warn("load_x - section");
        }
        context.finish(nominal, jet)
    }

    /// First-order uncertainty for [`influence_reaction_a`], in the same argument order.
    /// # Usage
    /// Supply one [`Measured`] per plain argument; inputs are independent. Inspect the warning.
    /// # Errors
    /// Plain nominal errors, invalid `std_dev`, nonfinite propagation, or a nearby jump.
    /// # Examples
    /// ```
    /// use ricemath_beams::{influence::influence_reaction_a_u, uncertain::Measured};
    /// let result = influence_reaction_a_u(Measured::exact(4.0_f64), Measured::exact(1.0))?;
    /// assert_eq!(result.std_dev, 0.0);
    /// # Ok::<(), ricemath_beams::uncertain::UncertainError>(())
    /// ```
    /// # See also
    /// [`influence_reaction_a_propagate`] for correlated inputs and derivatives.
    ///
    /// # References
    ///
    /// Same method as `influence_reaction_a`.
    pub fn influence_reaction_a_u<T: Float>(
        span: Measured<T>,
        load_x: Measured<T>,
    ) -> Result<Uncertain<T, 2>, UncertainError> {
        check_finite(&[span, load_x])?;
        influence_reaction_a_propagate(
            [span.value(), load_x.value()],
            [span.std_dev(), load_x.std_dev()],
            None,
        )
    }

    /// Uncertainty and exact gradient for [`influence_reaction_a`].
    /// # Usage
    /// Array order is `span, load_x`. `None` means independent inputs.
    /// A correlation matrix must be symmetric, positive semidefinite, and have unit diagonal.
    /// Derivatives and uncertainty are calculated in f64 and rounded once to T.
    /// # Errors
    /// Plain nominal errors, invalid `std_dev` or correlation, nonfinite propagation, or a jump.
    /// # Examples
    /// ```
    /// use ricemath_beams::influence::influence_reaction_a_propagate;
    /// let result = influence_reaction_a_propagate([4.0_f64, 1.0], [0.0; 2], None)?;
    /// assert_eq!(result.std_dev, 0.0);
    /// # Ok::<(), ricemath_beams::uncertain::UncertainError>(())
    /// ```
    /// # See also
    /// [`influence_reaction_a_u`] for measured arguments.
    ///
    /// # References
    ///
    /// Same method as `influence_reaction_a`.
    pub fn influence_reaction_a_propagate<T: Float>(
        values: [T; 2],
        std_dev: [T; 2],
        correlation: Option<[[T; 2]; 2]>,
    ) -> Result<Uncertain<T, 2>, UncertainError> {
        let [span, load_x] = values;
        let nominal = influence_reaction_a(span, load_x)?;
        let context = Context::new(values, std_dev, correlation)?;
        let mut context = context;
        let [l, a] = context.jets;
        context.positive("span", l)?;
        context.position("load_x", a, l)?;
        let zero = Jet::constant(0.0);
        context.finish(
            nominal,
            influence_jet(InfluenceQuantity::ReactionA, [l, zero, a, zero, zero], true),
        )
    }

    /// First-order uncertainty for [`influence_reaction_b`], in the same argument order.
    /// # Usage
    /// Supply one [`Measured`] per plain argument; inputs are independent. Inspect the warning.
    /// # Errors
    /// Plain nominal errors, invalid `std_dev`, nonfinite propagation, or a nearby jump.
    /// # Examples
    /// ```
    /// use ricemath_beams::{influence::influence_reaction_b_u, uncertain::Measured};
    /// let result = influence_reaction_b_u(Measured::exact(4.0_f64), Measured::exact(1.0))?;
    /// assert_eq!(result.std_dev, 0.0);
    /// # Ok::<(), ricemath_beams::uncertain::UncertainError>(())
    /// ```
    /// # See also
    /// [`influence_reaction_b_propagate`] for correlated inputs and derivatives.
    ///
    /// # References
    ///
    /// Same method as `influence_reaction_b`.
    pub fn influence_reaction_b_u<T: Float>(
        span: Measured<T>,
        load_x: Measured<T>,
    ) -> Result<Uncertain<T, 2>, UncertainError> {
        check_finite(&[span, load_x])?;
        influence_reaction_b_propagate(
            [span.value(), load_x.value()],
            [span.std_dev(), load_x.std_dev()],
            None,
        )
    }

    /// Uncertainty and exact gradient for [`influence_reaction_b`].
    /// # Usage
    /// Array order is `span, load_x`. `None` means independent inputs.
    /// A correlation matrix must be symmetric, positive semidefinite, and have unit diagonal.
    /// Derivatives and uncertainty are calculated in f64 and rounded once to T.
    /// # Errors
    /// Plain nominal errors, invalid `std_dev` or correlation, nonfinite propagation, or a jump.
    /// # Examples
    /// ```
    /// use ricemath_beams::influence::influence_reaction_b_propagate;
    /// let result = influence_reaction_b_propagate([4.0_f64, 1.0], [0.0; 2], None)?;
    /// assert_eq!(result.std_dev, 0.0);
    /// # Ok::<(), ricemath_beams::uncertain::UncertainError>(())
    /// ```
    /// # See also
    /// [`influence_reaction_b_u`] for measured arguments.
    ///
    /// # References
    ///
    /// Same method as `influence_reaction_b`.
    pub fn influence_reaction_b_propagate<T: Float>(
        values: [T; 2],
        std_dev: [T; 2],
        correlation: Option<[[T; 2]; 2]>,
    ) -> Result<Uncertain<T, 2>, UncertainError> {
        let [span, load_x] = values;
        let nominal = influence_reaction_b(span, load_x)?;
        let context = Context::new(values, std_dev, correlation)?;
        let mut context = context;
        let [l, a] = context.jets;
        context.positive("span", l)?;
        context.position("load_x", a, l)?;
        let zero = Jet::constant(0.0);
        context.finish(
            nominal,
            influence_jet(InfluenceQuantity::ReactionB, [l, zero, a, zero, zero], true),
        )
    }

    /// First-order uncertainty for [`influence_shear`], in the same argument order.
    /// # Usage
    /// Supply one [`Measured`] per plain argument; inputs are independent. Inspect the warning.
    /// # Errors
    /// Plain nominal errors, invalid `std_dev`, nonfinite propagation, or a nearby jump.
    /// # Examples
    /// ```
    /// use ricemath_beams::{influence::influence_shear_u, uncertain::Measured};
    /// let result = influence_shear_u(Measured::exact(4.0_f64), Measured::exact(2.0), Measured::exact(1.0))?;
    /// assert_eq!(result.std_dev, 0.0);
    /// # Ok::<(), ricemath_beams::uncertain::UncertainError>(())
    /// ```
    /// # See also
    /// [`influence_shear_propagate`] for correlated inputs and derivatives.
    ///
    /// # References
    ///
    /// Same method as `influence_shear`.
    pub fn influence_shear_u<T: Float>(
        span: Measured<T>,
        section: Measured<T>,
        load_x: Measured<T>,
    ) -> Result<Uncertain<T, 3>, UncertainError> {
        check_finite(&[span, section, load_x])?;
        influence_shear_propagate(
            [span.value(), section.value(), load_x.value()],
            [span.std_dev(), section.std_dev(), load_x.std_dev()],
            None,
        )
    }

    /// Uncertainty and exact gradient for [`influence_shear`].
    /// # Usage
    /// Array order is `span, section, load_x`. `None` means independent inputs.
    /// A correlation matrix must be symmetric, positive semidefinite, and have unit diagonal.
    /// Derivatives and uncertainty are calculated in f64 and rounded once to T.
    /// # Errors
    /// Plain nominal errors, invalid `std_dev` or correlation, nonfinite propagation, or a jump.
    /// # Examples
    /// ```
    /// use ricemath_beams::influence::influence_shear_propagate;
    /// let result = influence_shear_propagate([4.0_f64, 2.0, 1.0], [0.0; 3], None)?;
    /// assert_eq!(result.std_dev, 0.0);
    /// # Ok::<(), ricemath_beams::uncertain::UncertainError>(())
    /// ```
    /// # See also
    /// [`influence_shear_u`] for measured arguments.
    ///
    /// # References
    ///
    /// Same method as `influence_shear`.
    pub fn influence_shear_propagate<T: Float>(
        values: [T; 3],
        std_dev: [T; 3],
        correlation: Option<[[T; 3]; 3]>,
    ) -> Result<Uncertain<T, 3>, UncertainError> {
        let [span, section, load_x] = values;
        let nominal = influence_shear(span, section, load_x)?;
        let context = Context::new(values, std_dev, correlation)?;
        let [l, x, a] = context.jets;
        let e = Jet::constant(1.0);
        let i = Jet::constant(1.0);
        uncertain_section(nominal, context, [l, x, a, e, i], InfluenceQuantity::Shear)
    }

    /// First-order uncertainty for [`influence_moment`], in the same argument order.
    /// # Usage
    /// Supply one [`Measured`] per plain argument; inputs are independent. Inspect the warning.
    /// # Errors
    /// Plain nominal errors, invalid `std_dev`, nonfinite propagation, or a nearby jump.
    /// # Examples
    /// ```
    /// use ricemath_beams::{influence::influence_moment_u, uncertain::Measured};
    /// let result = influence_moment_u(Measured::exact(4.0_f64), Measured::exact(2.0), Measured::exact(1.0))?;
    /// assert_eq!(result.std_dev, 0.0);
    /// # Ok::<(), ricemath_beams::uncertain::UncertainError>(())
    /// ```
    /// # See also
    /// [`influence_moment_propagate`] for correlated inputs and derivatives.
    ///
    /// # References
    ///
    /// Same method as `influence_moment`.
    pub fn influence_moment_u<T: Float>(
        span: Measured<T>,
        section: Measured<T>,
        load_x: Measured<T>,
    ) -> Result<Uncertain<T, 3>, UncertainError> {
        check_finite(&[span, section, load_x])?;
        influence_moment_propagate(
            [span.value(), section.value(), load_x.value()],
            [span.std_dev(), section.std_dev(), load_x.std_dev()],
            None,
        )
    }

    /// Uncertainty and exact gradient for [`influence_moment`].
    /// # Usage
    /// Array order is `span, section, load_x`. `None` means independent inputs.
    /// A correlation matrix must be symmetric, positive semidefinite, and have unit diagonal.
    /// Derivatives and uncertainty are calculated in f64 and rounded once to T.
    /// # Errors
    /// Plain nominal errors, invalid `std_dev` or correlation, nonfinite propagation, or a jump.
    /// # Examples
    /// ```
    /// use ricemath_beams::influence::influence_moment_propagate;
    /// let result = influence_moment_propagate([4.0_f64, 2.0, 1.0], [0.0; 3], None)?;
    /// assert_eq!(result.std_dev, 0.0);
    /// # Ok::<(), ricemath_beams::uncertain::UncertainError>(())
    /// ```
    /// # See also
    /// [`influence_moment_u`] for measured arguments.
    ///
    /// # References
    ///
    /// Same method as `influence_moment`.
    pub fn influence_moment_propagate<T: Float>(
        values: [T; 3],
        std_dev: [T; 3],
        correlation: Option<[[T; 3]; 3]>,
    ) -> Result<Uncertain<T, 3>, UncertainError> {
        let [span, section, load_x] = values;
        let nominal = influence_moment(span, section, load_x)?;
        let context = Context::new(values, std_dev, correlation)?;
        let [l, x, a] = context.jets;
        let e = Jet::constant(1.0);
        let i = Jet::constant(1.0);
        uncertain_section(nominal, context, [l, x, a, e, i], InfluenceQuantity::Moment)
    }

    /// First-order uncertainty for [`influence_deflection`], in the same argument order.
    /// # Usage
    /// Supply one [`Measured`] per plain argument; inputs are independent. Inspect the warning.
    /// # Errors
    /// Plain nominal errors, invalid `std_dev`, nonfinite propagation, or a nearby jump.
    /// # Examples
    /// ```
    /// use ricemath_beams::{influence::influence_deflection_u, uncertain::Measured};
    /// let result = influence_deflection_u(Measured::exact(4.0_f64), Measured::exact(2.0), Measured::exact(1.0), Measured::exact(2.0), Measured::exact(3.0))?;
    /// assert_eq!(result.std_dev, 0.0);
    /// # Ok::<(), ricemath_beams::uncertain::UncertainError>(())
    /// ```
    /// # See also
    /// [`influence_deflection_propagate`] for correlated inputs and derivatives.
    ///
    /// # References
    ///
    /// Same method as `influence_deflection`.
    pub fn influence_deflection_u<T: Float>(
        span: Measured<T>,
        section: Measured<T>,
        load_x: Measured<T>,
        e: Measured<T>,
        i: Measured<T>,
    ) -> Result<Uncertain<T, 5>, UncertainError> {
        check_finite(&[span, section, load_x, e, i])?;
        influence_deflection_propagate(
            [
                span.value(),
                section.value(),
                load_x.value(),
                e.value(),
                i.value(),
            ],
            [
                span.std_dev(),
                section.std_dev(),
                load_x.std_dev(),
                e.std_dev(),
                i.std_dev(),
            ],
            None,
        )
    }

    /// Uncertainty and exact gradient for [`influence_deflection`].
    /// # Usage
    /// Array order is `span, section, load_x, e, i`. `None` means independent inputs.
    /// A correlation matrix must be symmetric, positive semidefinite, and have unit diagonal.
    /// Derivatives and uncertainty are calculated in f64 and rounded once to T.
    /// # Errors
    /// Plain nominal errors, invalid `std_dev` or correlation, nonfinite propagation, or a jump.
    /// # Examples
    /// ```
    /// use ricemath_beams::influence::influence_deflection_propagate;
    /// let result = influence_deflection_propagate([4.0_f64, 2.0, 1.0, 2.0, 3.0], [0.0; 5], None)?;
    /// assert_eq!(result.std_dev, 0.0);
    /// # Ok::<(), ricemath_beams::uncertain::UncertainError>(())
    /// ```
    /// # See also
    /// [`influence_deflection_u`] for measured arguments.
    ///
    /// # References
    ///
    /// Same method as `influence_deflection`.
    pub fn influence_deflection_propagate<T: Float>(
        values: [T; 5],
        std_dev: [T; 5],
        correlation: Option<[[T; 5]; 5]>,
    ) -> Result<Uncertain<T, 5>, UncertainError> {
        let [span, section, load_x, e, i] = values;
        let nominal = influence_deflection(span, section, load_x, e, i)?;
        let context = Context::new(values, std_dev, correlation)?;
        let [l, x, a, e, i] = context.jets;
        uncertain_section(
            nominal,
            context,
            [l, x, a, e, i],
            InfluenceQuantity::Deflection,
        )
    }

    /// First-order uncertainty for [`influence_slope`], in the same argument order.
    /// # Usage
    /// Supply one [`Measured`] per plain argument; inputs are independent. Inspect the warning.
    /// # Errors
    /// Plain nominal errors, invalid `std_dev`, nonfinite propagation, or a nearby jump.
    /// # Examples
    /// ```
    /// use ricemath_beams::{influence::influence_slope_u, uncertain::Measured};
    /// let result = influence_slope_u(Measured::exact(4.0_f64), Measured::exact(2.0), Measured::exact(1.0), Measured::exact(2.0), Measured::exact(3.0))?;
    /// assert_eq!(result.std_dev, 0.0);
    /// # Ok::<(), ricemath_beams::uncertain::UncertainError>(())
    /// ```
    /// # See also
    /// [`influence_slope_propagate`] for correlated inputs and derivatives.
    ///
    /// # References
    ///
    /// Same method as `influence_slope`.
    pub fn influence_slope_u<T: Float>(
        span: Measured<T>,
        section: Measured<T>,
        load_x: Measured<T>,
        e: Measured<T>,
        i: Measured<T>,
    ) -> Result<Uncertain<T, 5>, UncertainError> {
        check_finite(&[span, section, load_x, e, i])?;
        influence_slope_propagate(
            [
                span.value(),
                section.value(),
                load_x.value(),
                e.value(),
                i.value(),
            ],
            [
                span.std_dev(),
                section.std_dev(),
                load_x.std_dev(),
                e.std_dev(),
                i.std_dev(),
            ],
            None,
        )
    }

    /// Uncertainty and exact gradient for [`influence_slope`].
    /// # Usage
    /// Array order is `span, section, load_x, e, i`. `None` means independent inputs.
    /// A correlation matrix must be symmetric, positive semidefinite, and have unit diagonal.
    /// Derivatives and uncertainty are calculated in f64 and rounded once to T.
    /// # Errors
    /// Plain nominal errors, invalid `std_dev` or correlation, nonfinite propagation, or a jump.
    /// # Examples
    /// ```
    /// use ricemath_beams::influence::influence_slope_propagate;
    /// let result = influence_slope_propagate([4.0_f64, 2.0, 1.0, 2.0, 3.0], [0.0; 5], None)?;
    /// assert_eq!(result.std_dev, 0.0);
    /// # Ok::<(), ricemath_beams::uncertain::UncertainError>(())
    /// ```
    /// # See also
    /// [`influence_slope_u`] for measured arguments.
    ///
    /// # References
    ///
    /// Same method as `influence_slope`.
    pub fn influence_slope_propagate<T: Float>(
        values: [T; 5],
        std_dev: [T; 5],
        correlation: Option<[[T; 5]; 5]>,
    ) -> Result<Uncertain<T, 5>, UncertainError> {
        let [span, section, load_x, e, i] = values;
        let nominal = influence_slope(span, section, load_x, e, i)?;
        let context = Context::new(values, std_dev, correlation)?;
        let [l, x, a, e, i] = context.jets;
        uncertain_section(nominal, context, [l, x, a, e, i], InfluenceQuantity::Slope)
    }
}

#[rustfmt::skip]
#[path = "generated/influence.rs"]
mod forms;
pub use forms::*;
