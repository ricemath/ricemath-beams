package beams

// CantileverPoint is a cantilever fixed at x = 0 with a downward point force P at A.
// For x < A, V=P and M=-P*(A-x); otherwise V=M=0. EI*d2y/dx2=M with y(0)=dy/dx(0)=0.
// Use consistent force and length units. Construct with NewCantileverPoint for input checks.
type CantileverPoint[T Float] struct{ length, a, p T }

// NewCantileverPoint returns a cantilever of length > 0 with 0 <= a <= length (from the
// fixed end) and finite p (force). It returns *InvalidInputError, checked in order, named
// length, a or p.
func NewCantileverPoint[T Float](length, a, p T) (CantileverPoint[T], error) {
	if err := checkPositive("length", length); err != nil {
		return CantileverPoint[T]{}, err
	}
	if err := checkPosition("a", a, length); err != nil {
		return CantileverPoint[T]{}, err
	}
	if err := checkFinite("p", p); err != nil {
		return CantileverPoint[T]{}, err
	}
	return CantileverPoint[T]{length, a, p}, nil
}

// Length returns the span in length units, with no errors.
func (b CantileverPoint[T]) Length() T { return b.length }

// Reactions returns ForceA = p and MomentA = -(p*a); *NoValueError on overflow.
func (b CantileverPoint[T]) Reactions() (Reactions[T], error) {
	return Reactions[T]{ForceA: b.p, MomentA: -(b.p * b.a)}.checked()
}

// At returns the response at x (shape values times the factors of p, length, e, i). It
// returns *InvalidInputError named x, e or i, or *NoValueError.
func (b CantileverPoint[T]) At(x, e, i T) (Response[T], error) {
	if err := checkAt(x, b.length, e, i); err != nil {
		return Response[T]{}, err
	}
	l, one, two, six := b.length, fromF64[T](1), fromF64[T](2), fromF64[T](6)
	al, xi := b.a/l, x/l
	var v, m, t, d T
	if x < b.a {
		dl := (b.a - x) / l
		v, m, t, d = one, -dl, -xi*(al+dl)/two, -xi*xi*(T(two*al)+dl)/six
	} else {
		dr := (x - b.a) / l
		t, d = -al*al/two, -al*al*(T(two*xi)+dr)/six
	}
	return factorsFromForce(b.p, l, e, i).response(v, m, t, d)
}

// Extremes returns the moment -p*a at x = 0 and the tip deflection at x = length. It
// returns *InvalidInputError named e or i, or *NoValueError.
func (b CantileverPoint[T]) Extremes(e, i T) (Extremes[T], error) {
	if err := checkStiffness(e, i); err != nil {
		return Extremes[T]{}, err
	}
	l, two, six := b.length, fromF64[T](2), fromF64[T](6)
	f := factorsFromForce(b.p, l, e, i)
	al, be := b.a/l, (l-b.a)/l
	return Extremes[T]{
		Moment:     Extreme[T]{f.moment * -al, 0},
		Deflection: Extreme[T]{f.deflection * (-al * al * (two + be) / six), l},
	}.checked()
}

// CantileverUniform is a cantilever fixed at x = 0 with a downward uniform load W on its
// full length.
// V=W*(L-x), M=-W*(L-x)^2/2, and EI*d2y/dx2=M with y(0)=dy/dx(0)=0.
// W has force/length units. Construct with NewCantileverUniform for input checks.
type CantileverUniform[T Float] struct{ length, w T }

// NewCantileverUniform returns a cantilever of length > 0 and finite w (force per length).
// It returns *InvalidInputError, checked in order, named length or w.
func NewCantileverUniform[T Float](length, w T) (CantileverUniform[T], error) {
	if err := checkPositive("length", length); err != nil {
		return CantileverUniform[T]{}, err
	}
	if err := checkFinite("w", w); err != nil {
		return CantileverUniform[T]{}, err
	}
	return CantileverUniform[T]{length, w}, nil
}

// Length returns the span in length units, with no errors.
func (b CantileverUniform[T]) Length() T { return b.length }

// Reactions returns ForceA = w*length and MomentA = -(w*length)*length/2, in force and
// force*length units; *NoValueError on overflow.
func (b CantileverUniform[T]) Reactions() (Reactions[T], error) {
	f := b.w * b.length
	return Reactions[T]{ForceA: f, MomentA: -(f * b.length) / fromF64[T](2)}.checked()
}

// At returns the response at x. It returns *InvalidInputError named x, e or i, or
// *NoValueError.
// Response units are force, force*length, radians and length; e is force/length^2 and i is length^4.
func (b CantileverUniform[T]) At(x, e, i T) (Response[T], error) {
	if err := checkAt(x, b.length, e, i); err != nil {
		return Response[T]{}, err
	}
	l, one, two, three := b.length, fromF64[T](1), fromF64[T](2), fromF64[T](3)
	xi, xr := x/l, (l-x)/l
	return factorsFromForce(b.w*l, l, e, i).response(
		xr,
		-xr*xr/two,
		-xi*(one+xr+T(xr*xr))/fromF64[T](6),
		-xi*xi*(three+T(two*xr)+T(xr*xr))/fromF64[T](24),
	)
}

// Extremes returns -w*length^2/2 at x = 0 and -w*length^4/(8*e*i) at x = length,
// evaluated through ratio factors. Value units are force*length and length. It returns
// *InvalidInputError named e or i, or *NoValueError.
func (b CantileverUniform[T]) Extremes(e, i T) (Extremes[T], error) {
	if err := checkStiffness(e, i); err != nil {
		return Extremes[T]{}, err
	}
	l := b.length
	f := factorsFromForce(b.w*l, l, e, i)
	return Extremes[T]{
		Moment:     Extreme[T]{-f.moment / fromF64[T](2), 0},
		Deflection: Extreme[T]{-f.deflection / fromF64[T](8), l},
	}.checked()
}
