package beams

// SimpleCouple integrates EI*y"=M for a clockwise couple m at a. Units: length and force*length. NewSimpleCouple validates inputs.
type SimpleCouple[T Float] struct{ span, a, m T }

// NewSimpleCouple constructs a simple span. Units: span,a length; m force*length. InvalidInputError checks span>0, a inside span, then finite m.
func NewSimpleCouple[T Float](span, a, m T) (SimpleCouple[T], error) {
	return checkedBeam(SimpleCouple[T]{span, a, m}, checkPositive("span", span), checkPosition("a", a, span), checkFinite("m", m))
}

// Length returns L=span in length units; no errors.
func (b SimpleCouple[T]) Length() T { return b.span }

// Reactions returns Fa=-m/L, Fb=m/L in force units. NoValueError reports overflow.
func (b SimpleCouple[T]) Reactions() (Reactions[T], error) {
	r := b.m / b.span
	return Reactions[T]{-r, r, r * 0, r * 0}.checked()
}

// At integrates EI*y"=M with a right-side jump m at a. Units: force, moment, radians, length; e force/length², i length⁴. Errors: InvalidInputError for x,e,i in order; NoValueError for overflow.
func (b SimpleCouple[T]) At(x, e, i T) (Response[T], error) {
	if err := checkAt(x, b.span, e, i); err != nil {
		return Response[T]{}, err
	}
	l := b.span
	al, be, xi, xr := b.a/l, (l-b.a)/l, x/l, (l-x)/l
	var m, t, d T
	if x < b.a {
		m = -xi
		t = (1 - T(3*be*be) - T(3*xi*xi)) / 6
		d = xi * (T(xr*(1+xi)) - T(3*be*be)) / 6
	} else {
		m = xr
		t = (1 - T(3*al*al) - T(3*xr*xr)) / 6
		d = -xr * (T(xi*(1+xr)) - T(3*al*al)) / 6
	}
	return factorsFromMoment(b.m, l, e, i).response(-1, m, t, d)
}

// SimpleEndMoments has M=ma*(1-x/L)+mb*x/L with sagging-positive end moments. Units: length, force*length. Constructor validates inputs.
type SimpleEndMoments[T Float] struct{ span, ma, mb T }

// NewSimpleEndMoments constructs a span with end moments. Units: span length; ma,mb force*length. InvalidInputError checks span>0, finite ma, then finite mb.
func NewSimpleEndMoments[T Float](span, ma, mb T) (SimpleEndMoments[T], error) {
	return checkedBeam(SimpleEndMoments[T]{span, ma, mb}, checkPositive("span", span), checkFinite("ma", ma), checkFinite("mb", mb))
}

// Length returns L=span in length units; no errors.
func (b SimpleEndMoments[T]) Length() T { return b.span }

// Reactions returns Fa=(mb-ma)/L, Fb=-Fa in force units. NoValueError reports overflow.
func (b SimpleEndMoments[T]) Reactions() (Reactions[T], error) {
	r := (b.mb - b.ma) / b.span
	return Reactions[T]{r, -r, r * 0, r * 0}.checked()
}

// At integrates EI*y"=ma*(1-x/L)+mb*x/L. Units: force, moment, radians, length; e force/length², i length⁴. Errors: InvalidInputError for x,e,i in order; NoValueError for overflow.
func (b SimpleEndMoments[T]) At(x, e, i T) (Response[T], error) {
	if err := checkAt(x, b.span, e, i); err != nil {
		return Response[T]{}, err
	}
	l := b.span
	xi, xr := x/l, (l-x)/l
	sa, sb := (b.ma/e)*(l/i), (b.mb/e)*(l/i)
	return Response[T]{
		(b.mb - b.ma) / l, T(b.ma*xr) + T(b.mb*xi),
		T(sa*(-(2-T(6*xi)+T(3*xi*xi))/6)) + T(sb*(-(1-T(3*xi*xi))/6)),
		T((sa*l)*(-xi*xr*(1+xr)/6)) + T((sb*l)*(-xi*xr*(1+xi)/6)),
	}.checked()
}
