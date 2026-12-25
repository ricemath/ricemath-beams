//! Optional first-order propagation of standard uncertainties.
//!
//! Nominal values use the plain functions. Derivatives and covariance arithmetic use
//! `f64`, including for `f32` callers. No allocation or process-wide state is used.

use core::fmt::{self, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

use crate::{Error, Float};

/// A nominal number and its standard deviation, in the same units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measured<T> {
    /// Nominal input.
    pub value: T,
    /// Nonnegative finite standard deviation; zero means exact.
    pub std_dev: T,
}

impl<T: Float> Measured<T> {
    /// Checks a finite nominal value and a nonnegative finite standard deviation.
    /// # Usage
    /// Use one measured number for each argument of an uncertain call.
    /// # Errors
    /// Invalid standard deviations name `std_dev`; nonfinite nominal values name `value`.
    /// # Examples
    /// ```
    /// use ricemath_beams::uncertain::Measured;
    /// assert_eq!(Measured::new(2.0_f64, 0.1)?.value, 2.0);
    /// # Ok::<(), ricemath_beams::uncertain::UncertainError>(())
    /// ```
    /// # See also
    /// [`Self::exact`] for an input without uncertainty.
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#measurednew`.
    /// Source: derived in this repository, see the method section.
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        check_std_dev(std_dev)?;
        if !value.is_finite() {
            return Err(UncertainError::InvalidInput {
                name: "value",
                reason: "must be finite",
            });
        }
        Ok(Self { value, std_dev })
    }

    /// Marks an input as exact; the receiving function checks its nominal range.
    /// # Usage
    /// Use for known constants in an uncertain call.
    /// # Examples
    /// ```
    /// use ricemath_beams::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f32).std_dev, 0.0);
    /// ```
    /// # See also
    /// [`Self::new`] for a measured input.
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#measuredexact`.
    /// Source: derived in this repository, see the method section.
    #[must_use]
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }
}

/// An error specific to uncertain calls; plain errors are unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A malformed uncertainty or nominal input.
    InvalidInput {
        /// Input name.
        name: &'static str,
        /// Explanation.
        reason: &'static str,
    },
    /// A plain nominal evaluation failed.
    Nominal(Error),
    /// The correlation matrix is invalid.
    Correlation {
        /// Explanation.
        reason: &'static str,
    },
    /// A scalar output crosses a discontinuity.
    Jump {
        /// Name of the branch quantity.
        input: &'static str,
    },
    /// Propagated values or derivatives exceed the output type.
    NonFinite,
}

impl Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::Nominal(error) => Display::fmt(error, f),
            Self::Correlation { reason } => write!(f, "invalid correlation: {reason}"),
            Self::Jump { input } => write!(f, "output unavailable: jump near {input}"),
            Self::NonFinite => {
                f.write_str("uncertain result or derivative is not finite in the type")
            }
        }
    }
}

impl core::error::Error for UncertainError {}

impl From<Error> for UncertainError {
    fn from(error: Error) -> Self {
        Self::Nominal(error)
    }
}

/// All input names whose two-standard-deviation interval reaches a limit or corner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Warning {
    names: [Option<&'static str>; 8],
}

impl Warning {
    /// Whether this warning names the specified input or branch quantity.
    /// # Usage
    /// Inspect warnings programmatically as well as displaying them.
    /// # Examples
    /// ```
    /// use ricemath_beams::{influence::influence_reaction_a_u, uncertain::Measured};
    /// let r = influence_reaction_a_u(Measured::exact(4.0_f64), Measured::new(0.1, 0.1)?)?;
    /// assert!(r.warning.unwrap().contains("load_x"));
    /// # Ok::<(), ricemath_beams::uncertain::UncertainError>(())
    /// ```
    /// # See also
    /// [`Uncertain::warning`].
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#warningcontains`.
    /// Source: derived in this repository, see the method section.
    #[must_use]
    pub fn contains(&self, input: &str) -> bool {
        self.names.iter().flatten().any(|name| *name == input)
    }
}

impl Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("near_limit: ")?;
        let mut separator = "";
        for name in self.names.iter().flatten() {
            write!(f, "{separator}{name}")?;
            separator = ", ";
        }
        Ok(())
    }
}

/// An available uncertain result and its complete gradient in input argument order.
#[must_use = "inspect the warning as well as the nominal value and standard deviation"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Uncertain<T, const N: usize> {
    /// Nominal value, with the same bits as the plain call.
    pub value: T,
    /// Standard deviation in output units.
    pub std_dev: T,
    /// A limit or corner warning, naming every affected input.
    pub warning: Option<Warning>,
    /// Full partial derivatives in input argument order.
    pub gradient: [T; N],
}

impl<T: Display, const N: usize> Display for Uncertain<T, N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(warning) = self.warning {
            write!(f, " ({warning})")?;
        }
        Ok(())
    }
}

fn check_std_dev<T: Float>(std_dev: T) -> Result<(), UncertainError> {
    if !std_dev.is_finite() || std_dev < T::ZERO {
        return Err(UncertainError::InvalidInput {
            name: "std_dev",
            reason: "must be finite and nonnegative",
        });
    }
    Ok(())
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Jet<const N: usize> {
    pub(crate) value: f64,
    pub(crate) gradient: [f64; N],
}

impl<const N: usize> Jet<N> {
    pub(crate) fn constant(value: f64) -> Self {
        Self {
            value,
            gradient: [0.0; N],
        }
    }
    fn variable(value: f64, index: usize) -> Self {
        Self {
            value,
            gradient: core::array::from_fn(|j| if j == index { 1.0 } else { 0.0 }),
        }
    }
}

impl<const N: usize> Add for Jet<N> {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        let mut gradient = self.gradient;
        for (d, b) in gradient.iter_mut().zip(other.gradient) {
            *d += b;
        }
        Self {
            value: self.value + other.value,
            gradient,
        }
    }
}
impl<const N: usize> Sub for Jet<N> {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        let mut gradient = self.gradient;
        for (d, b) in gradient.iter_mut().zip(other.gradient) {
            *d -= b;
        }
        Self {
            value: self.value - other.value,
            gradient,
        }
    }
}
impl<const N: usize> Neg for Jet<N> {
    type Output = Self;
    fn neg(self) -> Self {
        Self {
            value: -self.value,
            gradient: self.gradient.map(|d| -d),
        }
    }
}
fn product_gradient<const N: usize>(a: Jet<N>, b: Jet<N>) -> [f64; N] {
    let mut gradient = a.gradient;
    for (d, db) in gradient.iter_mut().zip(b.gradient) {
        *d = *d * b.value + a.value * db;
    }
    gradient
}
impl<const N: usize> Mul for Jet<N> {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        Self {
            value: self.value * other.value,
            gradient: product_gradient(self, other),
        }
    }
}
fn quotient_gradient<const N: usize>(a: Jet<N>, b: Jet<N>, ratio: f64) -> [f64; N] {
    let mut gradient = a.gradient;
    for (d, db) in gradient.iter_mut().zip(b.gradient) {
        *d = (*d - ratio * db) / b.value;
    }
    gradient
}
impl<const N: usize> Div for Jet<N> {
    type Output = Self;
    fn div(self, other: Self) -> Self {
        let value = self.value / other.value;
        Self {
            value,
            gradient: quotient_gradient(self, other, value),
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Context<T, const N: usize> {
    pub(crate) jets: [Jet<N>; N],
    std_dev: [f64; N],
    // A square root of the correlation matrix: r = factor * factor^T.
    factor: [[f64; N]; N],
    warning: Option<Warning>,
    marker: core::marker::PhantomData<T>,
}

impl<T: Float, const N: usize> Context<T, N> {
    pub(crate) fn new(
        values: [T; N],
        std_dev: [T; N],
        correlation: Option<[[T; N]; N]>,
    ) -> Result<Self, UncertainError> {
        for u in std_dev {
            check_std_dev(u)?;
        }
        let factor = correlation_factor(correlation)?;
        Ok(Self {
            jets: core::array::from_fn(|j| {
                Jet::variable(values.get(j).copied().unwrap_or(T::ZERO).to_f64(), j)
            }),
            std_dev: std_dev.map(Float::to_f64),
            factor,
            warning: None,
            marker: core::marker::PhantomData,
        })
    }

    pub(crate) fn sigma(&self, value: Jet<N>) -> Result<f64, UncertainError> {
        let weighted = core::array::from_fn::<_, N, _>(|j| {
            let g = value.gradient.get(j).copied().unwrap_or(0.0);
            let u = self.std_dev.get(j).copied().unwrap_or(0.0);
            if u == 0.0 { 0.0 } else { g * u }
        });
        let mut norm = 0.0_f64;
        for j in 0..N {
            let mut component = 0.0;
            for (row, w) in self.factor.iter().zip(weighted) {
                component += row.get(j).copied().unwrap_or(0.0) * w;
            }
            // Scaled Euclidean norm avoids squaring very large or very small uncertainties.
            let high = norm.max(component.abs());
            if high != 0.0 {
                norm = high
                    * libm::sqrt(
                        (norm / high) * (norm / high) + (component / high) * (component / high),
                    );
            }
        }
        if norm.is_finite() {
            Ok(norm)
        } else {
            Err(UncertainError::NonFinite)
        }
    }

    pub(crate) fn warn(&mut self, name: &'static str) {
        let warning = self.warning.get_or_insert(Warning { names: [None; 8] });
        if !warning.contains(name) {
            if let Some(slot) = warning.names.iter_mut().find(|slot| slot.is_none()) {
                *slot = Some(name);
            }
        }
    }

    pub(crate) fn positive(
        &mut self,
        name: &'static str,
        input: Jet<N>,
    ) -> Result<(), UncertainError> {
        if self.sigma(input)? > 0.0 && input.value <= 2.0 * self.sigma(input)? {
            self.warn(name);
        }
        Ok(())
    }

    pub(crate) fn position(
        &mut self,
        name: &'static str,
        input: Jet<N>,
        length: Jet<N>,
    ) -> Result<(), UncertainError> {
        let upper = length - input;
        let low_sigma = self.sigma(input)?;
        let high_sigma = self.sigma(upper)?;
        if (low_sigma > 0.0 && input.value <= 2.0 * low_sigma)
            || (high_sigma > 0.0 && upper.value <= 2.0 * high_sigma)
        {
            self.warn(name);
        }
        Ok(())
    }

    pub(crate) fn near(&self, difference: Jet<N>) -> Result<bool, UncertainError> {
        let sigma = self.sigma(difference)?;
        Ok(sigma > 0.0 && difference.value.abs() <= 2.0 * sigma)
    }

    pub(crate) fn finish(
        &self,
        nominal: T,
        jet: Jet<N>,
    ) -> Result<Uncertain<T, N>, UncertainError> {
        let std_dev = T::from_f64(self.sigma(jet)?);
        let gradient = jet.gradient.map(T::from_f64);
        if !std_dev.is_finite() || gradient.iter().any(|d| !d.is_finite()) {
            return Err(UncertainError::NonFinite);
        }
        Ok(Uncertain {
            value: nominal,
            std_dev,
            warning: self.warning,
            gradient,
        })
    }
}

fn correlation_factor<T: Float, const N: usize>(
    matrix: Option<[[T; N]; N]>,
) -> Result<[[f64; N]; N], UncertainError> {
    let Some(matrix) = matrix else {
        return Ok(core::array::from_fn(|i| {
            core::array::from_fn(|j| if i == j { 1.0 } else { 0.0 })
        }));
    };
    let invalid = |reason| UncertainError::Correlation { reason };
    for (i, row) in matrix.iter().enumerate() {
        for (j, x) in row.iter().enumerate() {
            let transpose = matrix
                .get(j)
                .and_then(|r| r.get(i))
                .copied()
                .unwrap_or(T::ZERO);
            if !x.is_finite() || x.abs() > T::ONE || *x != transpose {
                return Err(invalid("must be finite, symmetric, and between -1 and 1"));
            }
            if i == j && *x != T::ONE {
                return Err(invalid("diagonal must equal 1"));
            }
        }
    }
    let mut factor = [[0.0; N]; N];
    // Tolerance only covers roundoff of the factorization in f64, even for f32 input.
    let tolerance = 64.0 * f64::EPSILON;
    for (i, row) in matrix.iter().enumerate() {
        for (j, x) in row.iter().enumerate().take(i + 1) {
            let ri = factor.get(i).copied().unwrap_or([0.0; N]);
            let rj = factor.get(j).copied().unwrap_or([0.0; N]);
            let dot: f64 = ri.iter().zip(rj).take(j).map(|(a, b)| a * b).sum();
            let residual = x.to_f64() - dot;
            let entry = if i == j {
                if residual < -tolerance {
                    return Err(invalid("must be positive semidefinite"));
                }
                libm::sqrt(residual.max(0.0))
            } else {
                let diagonal = rj.get(j).copied().unwrap_or(0.0);
                if diagonal == 0.0 {
                    if residual.abs() > tolerance {
                        return Err(invalid("must be positive semidefinite"));
                    }
                    0.0
                } else {
                    residual / diagonal
                }
            };
            if let Some(slot) = factor.get_mut(i).and_then(|r| r.get_mut(j)) {
                *slot = entry;
            }
        }
    }
    Ok(factor)
}

// Jet is internal. Smooth adapters compare only in nominal domain checks; the
// point adapter explicitly enumerates its section and extrema branch formulas.
impl<const N: usize> crate::float::private::Sealed for Jet<N> {}
impl<const N: usize> PartialEq for Jet<N> {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}
impl<const N: usize> PartialOrd for Jet<N> {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.value.partial_cmp(&other.value)
    }
}
impl<const N: usize> Display for Jet<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.value, f)
    }
}
impl<const N: usize> Float for Jet<N> {
    const ZERO: Self = Self {
        value: 0.0,
        gradient: [0.0; N],
    };
    const ONE: Self = Self {
        value: 1.0,
        gradient: [0.0; N],
    };
    const EPSILON: Self = Self {
        value: f64::EPSILON,
        gradient: [0.0; N],
    };
    const MAX: Self = Self {
        value: f64::MAX,
        gradient: [0.0; N],
    };
    const MANTISSA_DIGITS: u32 = f64::MANTISSA_DIGITS;
    fn from_f64(value: f64) -> Self {
        Self::constant(value)
    }
    fn to_f64(self) -> f64 {
        self.value
    }
    fn abs(self) -> Self {
        if self.value < 0.0 {
            -self
        } else if self.value > 0.0 {
            self
        } else {
            Self {
                value: 0.0,
                gradient: self.gradient.map(|d| if d == 0.0 { 0.0 } else { f64::NAN }),
            }
        }
    }
    fn sqrt(self) -> Self {
        let value = libm::sqrt(self.value);
        Self {
            value,
            gradient: self
                .gradient
                .map(|d| if d == 0.0 { 0.0 } else { d / (2.0 * value) }),
        }
    }
    fn is_nan(self) -> bool {
        self.value.is_nan()
    }
    fn is_finite(self) -> bool {
        self.value.is_finite()
    }
}

/// Why one field of a multiple-output result is unavailable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unavailable {
    /// The field crosses a discontinuity in the named branch quantity.
    Jump {
        /// Branch quantity that crosses the seam.
        input: &'static str,
    },
}
impl Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Jump { input } => write!(f, "jump near {input}"),
        }
    }
}

/// Reactions with availability reported independently for each component.
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UncertainReactions<T, const N: usize> {
    /// Upward force at support A.
    pub force_a: Result<Uncertain<T, N>, Unavailable>,
    /// Upward force at support B.
    pub force_b: Result<Uncertain<T, N>, Unavailable>,
    /// Moment at support A.
    pub moment_a: Result<Uncertain<T, N>, Unavailable>,
    /// Moment at support B.
    pub moment_b: Result<Uncertain<T, N>, Unavailable>,
}

/// Section response with availability reported independently for each component.
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UncertainResponse<T, const N: usize> {
    /// Right-side shear.
    pub shear: Result<Uncertain<T, N>, Unavailable>,
    /// Sagging-positive moment.
    pub moment: Result<Uncertain<T, N>, Unavailable>,
    /// Counterclockwise slope.
    pub slope: Result<Uncertain<T, N>, Unavailable>,
    /// Upward deflection.
    pub deflection: Result<Uncertain<T, N>, Unavailable>,
}

/// Extreme value and its position, each with its own availability.
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UncertainExtreme<T, const N: usize> {
    /// Signed extreme value.
    pub value: Result<Uncertain<T, N>, Unavailable>,
    /// Position measured from the left end.
    pub x: Result<Uncertain<T, N>, Unavailable>,
}

/// Largest signed moment and deflection, with their positions.
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UncertainExtremes<T, const N: usize> {
    /// Largest absolute moment, retaining its sign.
    pub moment: UncertainExtreme<T, N>,
    /// Largest absolute deflection, retaining its sign.
    pub deflection: UncertainExtreme<T, N>,
}

mod smooth;
pub use smooth::{
    MeasuredCantileverEndCouple, MeasuredCantileverTriangular, MeasuredCantileverUniform,
    MeasuredFixedUniform, MeasuredProppedUniform, MeasuredSimpleTriangular, MeasuredSimpleUniform,
};

fn finish_reactions<T: Float, const N: usize>(
    context: &Context<T, N>,
    plain: crate::Reactions<T>,
    jet: crate::Reactions<Jet<N>>,
) -> Result<UncertainReactions<T, N>, UncertainError> {
    Ok(UncertainReactions {
        force_a: Ok(context.finish(plain.force_a, jet.force_a)?),
        force_b: Ok(context.finish(plain.force_b, jet.force_b)?),
        moment_a: Ok(context.finish(plain.moment_a, jet.moment_a)?),
        moment_b: Ok(context.finish(plain.moment_b, jet.moment_b)?),
    })
}
fn finish_response<T: Float, const N: usize>(
    context: &Context<T, N>,
    plain: crate::Response<T>,
    jet: crate::Response<Jet<N>>,
) -> Result<UncertainResponse<T, N>, UncertainError> {
    Ok(UncertainResponse {
        shear: Ok(context.finish(plain.shear, jet.shear)?),
        moment: Ok(context.finish(plain.moment, jet.moment)?),
        slope: Ok(context.finish(plain.slope, jet.slope)?),
        deflection: Ok(context.finish(plain.deflection, jet.deflection)?),
    })
}
fn finish_extremes<T: Float, const N: usize>(
    context: &Context<T, N>,
    plain: crate::Extremes<T>,
    jet: crate::Extremes<Jet<N>>,
) -> Result<UncertainExtremes<T, N>, UncertainError> {
    let finish = |p: crate::Extreme<T>, j: crate::Extreme<Jet<N>>| -> Result<_, UncertainError> {
        Ok(UncertainExtreme {
            value: Ok(context.finish(p.value, j.value)?),
            x: Ok(context.finish(p.x, j.x)?),
        })
    };
    Ok(UncertainExtremes {
        moment: finish(plain.moment, jet.moment)?,
        deflection: finish(plain.deflection, jet.deflection)?,
    })
}

mod point;
pub use point::{MeasuredCantileverPoint, MeasuredSimplePoint};
mod end_moments;
pub use end_moments::MeasuredSimpleEndMoments;
