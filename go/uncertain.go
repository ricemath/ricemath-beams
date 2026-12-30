package beams

import (
	"fmt"
	"math"
	"strings"
)

// Measured is a nominal number and a standard deviation in the same units. Zero is exact.
type Measured[T Float] struct{ Value, StdDev T }

// NewMeasured checks the standard deviation before the nominal value.
func NewMeasured[T Float](value, stdDev T) (Measured[T], error) {
	if err := checkStdDev(stdDev); err != nil {
		return Measured[T]{}, err
	}
	if err := checkFinite("value", value); err != nil {
		return Measured[T]{}, err
	}
	return Measured[T]{value, stdDev}, nil
}

// Exact marks a constant; the receiving function checks its range.
func Exact[T Float](value T) Measured[T] { return Measured[T]{Value: value} }

// Warning names all inputs whose two-standard-deviation interval reaches a limit or corner.
type Warning struct{ Names []string }

// Contains reports whether the warning names input.
func (w Warning) Contains(input string) bool {
	for _, n := range w.Names {
		if n == input {
			return true
		}
	}
	return false
}
func (w Warning) String() string { return "near_limit: " + strings.Join(w.Names, ", ") }

// Uncertain is one output with a complete gradient in input order. Err marks an unavailable output.
type Uncertain[T Float] struct {
	Value, StdDev T
	Gradient      []T
	Warning       *Warning
	Err           error
}

func (u Uncertain[T]) String() string {
	if u.Err != nil {
		return u.Err.Error()
	}
	s := fmt.Sprintf("%v +/- %v", u.Value, u.StdDev)
	if u.Warning != nil {
		s += " (" + u.Warning.String() + ")"
	}
	return s
}

// CorrelationError describes an invalid correlation matrix.
type CorrelationError struct{ Reason string }

func (e *CorrelationError) Error() string { return "invalid correlation: " + e.Reason }

// JumpError names the branch quantity that makes an output unavailable.
type JumpError struct{ Input string }

func (e *JumpError) Error() string { return "output unavailable: jump near " + e.Input }

// UnavailableError explains why one component crosses a discontinuity.
type UnavailableError struct{ Input string }

func (e *UnavailableError) Error() string { return "jump near " + e.Input }

// Unwrap exposes the corresponding scalar jump through errors.As.
func (e *UnavailableError) Unwrap() error { return &JumpError{Input: e.Input} }

// NonFiniteUncertaintyError reports overflow in a derivative or propagated result.
type NonFiniteUncertaintyError struct{}

func (*NonFiniteUncertaintyError) Error() string {
	return "uncertain result or derivative is not finite in the type"
}

// UncertainReactions reports support components independently.
type UncertainReactions[T Float] struct{ ForceA, ForceB, MomentA, MomentB Uncertain[T] }

// UncertainResponse reports section components independently.
type UncertainResponse[T Float] struct{ Shear, Moment, Slope, Deflection Uncertain[T] }

// UncertainExtreme reports a signed extreme and its position independently.
type UncertainExtreme[T Float] struct{ Value, X Uncertain[T] }

// UncertainExtremes reports moment and deflection extrema.
type UncertainExtremes[T Float] struct{ Moment, Deflection UncertainExtreme[T] }

func checkStdDev[T Float](u T) error {
	if !isFinite(u) || u < 0 {
		return invalid("std_dev", "must be finite and nonnegative")
	}
	return nil
}

// jet uses f64 derivatives, including for f32 inputs, as in the Rust uncertainty module.
type jet struct {
	v float64
	g [6]float64
}

func jc(v float64) jet { return jet{v: v} }
func (a jet) add(b jet) jet {
	r := jc(a.v + b.v)
	for k := range r.g {
		r.g[k] = a.g[k] + b.g[k]
	}
	return r
}

func (a jet) sub(b jet) jet {
	r := jc(a.v - b.v)
	for k := range r.g {
		r.g[k] = a.g[k] - b.g[k]
	}
	return r
}

func (a jet) neg() jet {
	r := jc(-a.v)
	for k := range r.g {
		r.g[k] = -a.g[k]
	}
	return r
}

func (a jet) mul(b jet) jet {
	r := jc(a.v * b.v)
	for k := range r.g {
		r.g[k] = float64(a.g[k]*b.v) + float64(a.v*b.g[k])
	}
	return r
}

func (a jet) div(b jet) jet {
	r := jc(a.v / b.v)
	for k := range r.g {
		r.g[k] = (a.g[k] - float64(r.v*b.g[k])) / b.v
	}
	return r
}

func (a jet) root() jet {
	r := jc(math.Sqrt(a.v))
	for k := range r.g {
		if a.g[k] != 0 {
			r.g[k] = a.g[k] / (2 * r.v)
		}
	}
	return r
}

type uncertaintyContext struct {
	jets       []jet
	deviations []float64
	factor     [][]float64
	names      []string
	err        error
}

func newUncertaintyContext[T Float](values, deviations []T, correlation [][]T) (*uncertaintyContext, error) {
	n := len(values)
	if err := checkLen("std_dev", deviations, n); err != nil {
		return nil, err
	}
	c := &uncertaintyContext{jets: make([]jet, n), deviations: make([]float64, n), factor: make([][]float64, n)}
	for k, u := range deviations {
		if err := checkStdDev(u); err != nil {
			return nil, err
		}
		c.deviations[k] = float64(u)
		c.jets[k] = jc(float64(values[k]))
		c.jets[k].g[k] = 1
		c.factor[k] = make([]float64, n)
	}
	if correlation == nil {
		for k := range n {
			c.factor[k][k] = 1
		}
		return c, nil
	}
	return factorCorrelation(c, correlation)
}

func (c *uncertaintyContext) sigma(a jet) float64 {
	norm := 0.0
	for j := range c.jets {
		component := 0.0
		for k, u := range c.deviations {
			w := 0.0
			if u != 0 {
				w = a.g[k] * u
			}
			component += float64(c.factor[k][j] * w)
		}
		high := math.Max(norm, math.Abs(component))
		if high != 0 {
			norm = high * math.Sqrt(float64((norm/high)*(norm/high))+float64((component/high)*(component/high)))
		}
	}
	if !isFinite(norm) {
		c.err = &NonFiniteUncertaintyError{}
	}
	return norm
}

func (c *uncertaintyContext) warn(name string) {
	for _, n := range c.names {
		if n == name {
			return
		}
	}
	c.names = append(c.names, name)
}

func (c *uncertaintyContext) positive(name string, a jet) {
	s := c.sigma(a)
	if s > 0 && a.v <= 2*s {
		c.warn(name)
	}
}

func (c *uncertaintyContext) position(name string, a, l jet) {
	upper := l.sub(a)
	lo, hi := c.sigma(a), c.sigma(upper)
	if (lo > 0 && a.v <= 2*lo) || (hi > 0 && upper.v <= 2*hi) {
		c.warn(name)
	}
}

func (c *uncertaintyContext) near(a jet) bool { s := c.sigma(a); return s > 0 && math.Abs(a.v) <= 2*s }

func finishUncertain[T Float](c *uncertaintyContext, nominal T, a jet) (Uncertain[T], error) {
	r := Uncertain[T]{Value: nominal, StdDev: T(c.sigma(a)), Gradient: make([]T, len(c.jets))}
	for k := range r.Gradient {
		r.Gradient[k] = T(a.g[k])
		if !isFinite(r.Gradient[k]) {
			c.err = &NonFiniteUncertaintyError{}
		}
	}
	if !isFinite(r.StdDev) {
		c.err = &NonFiniteUncertaintyError{}
	}
	if c.err != nil {
		return Uncertain[T]{}, c.err
	}
	if len(c.names) > 0 {
		r.Warning = &Warning{Names: append([]string(nil), c.names...)}
	}
	return r, nil
}

func seamUncertain[T Float](c *uncertaintyContext, nominal T, a, b jet, step float64, input string) (Uncertain[T], error) {
	u, v := c.sigma(a), c.sigma(b)
	upper := math.Max(u, v)
	if c.err != nil {
		return Uncertain[T]{}, c.err
	}
	if step > 0.01*upper {
		return Uncertain[T]{Value: T(math.NaN()), StdDev: T(math.NaN()), Err: &UnavailableError{input}}, nil
	}
	if v > u {
		a = b
	}
	if upper > 0 {
		scale := (upper + step) / upper
		for k := range a.g {
			a.g[k] *= scale
		}
	}
	copyContext := *c
	copyContext.names = append([]string(nil), c.names...)
	copyContext.warn(input)
	return finishUncertain(&copyContext, nominal, a)
}

func measuredSlices[T Float](inputs ...Measured[T]) (values, deviations []T) {
	values, deviations = make([]T, len(inputs)), make([]T, len(inputs))
	for k, m := range inputs {
		values[k], deviations[k] = m.Value, m.StdDev
	}
	return values, deviations
}

func factorCorrelation[T Float](c *uncertaintyContext, correlation [][]T) (*uncertaintyContext, error) {
	n := len(c.jets)
	bad := func(reason string) (*uncertaintyContext, error) { return nil, &CorrelationError{reason} }
	if len(correlation) != n {
		return bad("matrix dimensions must match inputs")
	}
	for _, row := range correlation {
		if len(row) != n {
			return bad("matrix dimensions must match inputs")
		}
	}
	for k, row := range correlation {
		for j, x := range row {
			if !isFinite(x) || abs(x) > 1 || x != correlation[j][k] {
				return bad("must be finite, symmetric, and between -1 and 1")
			}
			if k == j && x != 1 {
				return bad("diagonal must equal 1")
			}
		}
	}
	const tolerance = 64 * 0x1p-52
	for k, row := range correlation {
		for j := 0; j <= k; j++ {
			dot := 0.0
			for h := 0; h < j; h++ {
				dot += float64(c.factor[k][h] * c.factor[j][h])
			}
			residual := float64(row[j]) - dot
			switch {
			case k == j:
				if residual < -tolerance {
					return bad("must be positive semidefinite")
				}
				c.factor[k][j] = math.Sqrt(math.Max(residual, 0))
			case c.factor[j][j] == 0:
				if math.Abs(residual) > tolerance {
					return bad("must be positive semidefinite")
				}
			default:
				c.factor[k][j] = residual / c.factor[j][j]
			}
		}
	}
	return c, nil
}
