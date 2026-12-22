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
