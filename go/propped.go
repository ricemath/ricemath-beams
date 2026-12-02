package beams

// ProppedPoint integrates EI*y"=M with a fixed left end and simple right support under force p at a. Positions use length units, p force units. Constructor validates inputs.
type ProppedPoint[T Float] struct{ span, a, p T }

// NewProppedPoint constructs force p at a on span. Units: length, force. *InvalidInputError checks span>0, a in [0,span], then finite p.
func NewProppedPoint[T Float](span, a, p T) (ProppedPoint[T], error) {
	return checkedBeam(ProppedPoint[T]{span, a, p}, checkPositive("span", span), checkPosition("a", a, span), checkFinite("p", p))
}

func (b ProppedPoint[T]) shapes(x T, before bool) [4]T {
	l := b.span
	al, be, xi, xr := b.a/l, (l-b.a)/l, x/l, (l-x)/l
	if before {
		dl := (b.a - x) / l
		c3 := 2 + T(al*(1+be))
		return [4]T{
			be * c3 / 2, -be * (T(al*(1+be)) - T(c3*xi)) / 2,
			-be * xi * (T(2*al*(1+be)) - T(c3*xi)) / 4,
			-be * xi * xi * (T(3*(1+be)*dl) + T(be*(3+be)*xi)) / 12,
		}
	}
	dr, a2 := (x-b.a)/l, al*al
	return [4]T{
		-a2 * (2 + be) / 2, a2 * (2 + be) * xr / 2,
		a2 * (be - T((2+be)*xr*xr)) / 4,
		-a2 * xr * (T((2+be)*dr*(be+xr)) + T(al*be*(3+be))) / 12,
	}
}

// Length returns L=span in length units; no errors.
func (b ProppedPoint[T]) Length() T { return b.span }

// Reactions returns Fb=p*alpha²*(2+beta)/2 and Ma=-p*L*alpha*beta*(1+beta)/2, Fa=p-Fb. Units: force, moment. Errors: *NoValueError.
func (b ProppedPoint[T]) Reactions() (Reactions[T], error) {
	l := b.span
	al, be := b.a/l, (l-b.a)/l
	return Reactions[T]{b.p * (be * (2 + T(al*(1+be))) / 2), b.p * (al * al * (2 + be) / 2), (b.p * l) * (-al * be * (1 + be) / 2), b.p * 0}.checked()
}

// At integrates EI*y"=M using ratio shapes, with right-side shear at a. Units: force, moment, radians, length; e force/length², i length⁴. Errors: *InvalidInputError for x,e,i in order, or *NoValueError.
func (b ProppedPoint[T]) At(x, e, i T) (Response[T], error) {
	if err := checkAt(x, b.span, e, i); err != nil {
		return Response[T]{}, err
	}
	y := b.shapes(x, x < b.a)
	return factorsFromForce(b.p, b.span, e, i).response(y[0], y[1], y[2], y[3])
}

// ProppedUniform has M=w*L²*(1-xi)*(4*xi-1)/8, fixed at zero and propped at L. w uses force/length units. Constructor validates inputs.
type ProppedUniform[T Float] struct{ span, w T }

// NewProppedUniform constructs full-span load w. Units: length, force/length. *InvalidInputError checks positive finite span then finite w.
func NewProppedUniform[T Float](span, w T) (ProppedUniform[T], error) {
	return checkedBeam(ProppedUniform[T]{span, w}, checkPositive("span", span), checkFinite("w", w))
}

// Length returns L=span in length units; no errors.
func (b ProppedUniform[T]) Length() T { return b.span }

// Reactions returns Fa=5*w*L/8, Fb=3*w*L/8, Ma=-w*L²/8. Units: force, moment. Errors: *NoValueError.
func (b ProppedUniform[T]) Reactions() (Reactions[T], error) {
	f := b.w * b.span
	return Reactions[T]{5 * f / 8, 3 * f / 8, -(f * b.span) / 8, f * 0}.checked()
}

// At integrates EI*y"=M with ratio shapes. Units: force, moment, radians, length; e force/length², i length⁴. Errors: *InvalidInputError for x,e,i in order, or *NoValueError.
func (b ProppedUniform[T]) At(x, e, i T) (Response[T], error) {
	l := b.span
	if err := checkAt(x, l, e, i); err != nil {
		return Response[T]{}, err
	}
	xi, xr := x/l, (l-x)/l
	return factorsFromForce(b.w*l, l, e, i).response((5-T(8*xi))/8, xr*(T(4*xi)-1)/8,
		-xi*(T(6-T(15*xi))+T(8*xi*xi))/48, -xi*xi*xr*(1+T(2*xr))/48)
}

// Extremes returns -w*L²/8 at zero and stationary deflection at L*(15-sqrt(33))/16. Units: moment, length. Errors: *InvalidInputError for e,i or *NoValueError.
func (b ProppedUniform[T]) Extremes(e, i T) (Extremes[T], error) {
	if err := checkStiffness(e, i); err != nil {
		return Extremes[T]{}, err
	}
	l := b.span
	f := factorsFromForce(b.w*l, l, e, i)
	q := (15 - sqrt(T(33))) / 16
	r := 1 - q
	return Extremes[T]{Extreme[T]{-f.moment / 8, l * 0}, Extreme[T]{f.deflection * (-q * q * r * (1 + T(2*r)) / 48), l * q}}.checked()
}

// ProppedPartialUniform integrates point-load Green shapes over [a1,a2] with intensity w. Positions use length units, w force/length. Constructor validates inputs.
type ProppedPartialUniform[T Float] struct{ span, a1, a2, w T }

// NewProppedPartialUniform constructs total load w*(a2-a1). Units: length, force/length. *InvalidInputError checks span,a1,a2,a2>a1, then finite w.
func NewProppedPartialUniform[T Float](span, a1, a2, w T) (ProppedPartialUniform[T], error) {
	return checkedBeam(ProppedPartialUniform[T]{span, a1, a2, w}, checkPartial("span", span, a1, a2, w))
}

func (b ProppedPartialUniform[T]) shapes(x T) [4]T {
	var y [4]T
	cut := min(max(x, b.a1), b.a2)
	for j, ends := range [][2]T{{b.a1, cut}, {cut, b.a2}} {
		lo, hi := ends[0], ends[1]
		if hi == lo {
			continue
		}
		weight := ((hi - lo) / (b.a2 - b.a1)) / 6
		mid := lo + (hi-lo)/2
		u := (ProppedPoint[T]{b.span, lo, 1}).shapes(x, j == 1)
		v := (ProppedPoint[T]{b.span, mid, 1}).shapes(x, j == 1)
		w := (ProppedPoint[T]{b.span, hi, 1}).shapes(x, j == 1)
		for k := range y {
			y[k] += T(weight * (T(u[k]+T(4*v[k])) + w[k]))
		}
	}
	return y
}

// Length returns L=span in length units; no errors.
func (b ProppedPartialUniform[T]) Length() T { return b.span }

// Reactions integrates Green shapes over the loaded interval. Units: force, moment. Errors: *NoValueError for nonfinite results.
func (b ProppedPartialUniform[T]) Reactions() (Reactions[T], error) {
	f := b.w * (b.a2 - b.a1)
	left, right := b.shapes(0), b.shapes(b.span)
	return Reactions[T]{f * left[0], -f * right[0], (f * b.span) * left[1], 0}.checked()
}

// At integrates EI*y"=M by exact cubic Simpson integration split at x. Units: force, moment, radians, length; e force/length², i length⁴. Errors: *InvalidInputError for x,e,i in order, or *NoValueError.
func (b ProppedPartialUniform[T]) At(x, e, i T) (Response[T], error) {
	if err := checkAt(x, b.span, e, i); err != nil {
		return Response[T]{}, err
	}
	y := b.shapes(x)
	return factorsFromForce(b.w*(b.a2-b.a1), b.span, e, i).response(y[0], y[1], y[2], y[3])
}
