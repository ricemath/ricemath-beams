package beams

// SimplePartialUniform integrates EI*y"=M for w over [a1,a2] on a simple span. Positions use length units, w force/length. Constructor checks inputs.
type SimplePartialUniform[T Float] struct{ span, a1, a2, w T }

// NewSimplePartialUniform applies total force w*(a2-a1). Units: lengths and force/length. *InvalidInputError checks span>0, a1,a2 in [0,span], a2>a1, then finite w, in order.
func NewSimplePartialUniform[T Float](span, a1, a2, w T) (SimplePartialUniform[T], error) {
	return checkedBeam(SimplePartialUniform[T]{span, a1, a2, w}, checkPartial("span", span, a1, a2, w))
}

// Length returns span in length units; no errors.
func (b SimplePartialUniform[T]) Length() T { return b.span }

// Reactions returns F*((L-a1)+(L-a2))/(2*L) and F*(a1+a2)/(2*L), F=w*(a2-a1), in force units. Errors: *NoValueError for nonfinite results.
func (b SimplePartialUniform[T]) Reactions() (Reactions[T], error) {
	f := b.w * (b.a2 - b.a1)
	return Reactions[T]{ForceA: f * (((b.span - b.a1) + (b.span - b.a2)) / (2 * b.span)), ForceB: f * ((b.a1 + b.a2) / (2 * b.span))}.checked()
}

// At integrates EI*y"=M in the three load regions, with zero support deflections. Units: force, moment, radians, length; e force/length², i length⁴. Errors: *InvalidInputError for x,e,i in order, or *NoValueError.
func (b SimplePartialUniform[T]) At(x, e, i T) (Response[T], error) {
	if err := checkAt(x, b.Length(), e, i); err != nil {
		return Response[T]{}, err
	}
	l := b.span
	a1, a2 := b.a1, b.a2
	c := a2 - a1
	al1, al2, be1, be2 := a1/l, a2/l, (l-a1)/l, (l-a2)/l
	kap, kapr, xi, xr, g := (al1+al2)/2, (be1+be2)/2, x/l, (l-x)/l, c/l
	var v, m, t, d T
	switch {
	case x < a1:
		aa := T(al1*(1+be1)) + T(al2*(1+be2))
		br := T(T(T(((a1-x)/l)*(al1+xi))+T(2*al1*be1))+T(((a2-x)/l)*(al2+xi))) + T(2*al2*be2)
		v, m = kapr, kapr*xi
		t = -kapr * (aa - T(6*xi*xi)) / 12
		d = -kapr * xi * br / 12
	case x < a2:
		aa := T(al1*(1+be1)) + T(al2*(1+be2))
		u := (x - a1) / l
		v = kapr - u/g
		m = T(kapr*xi) - u*u/(2*g)
		t = T(-kapr*(aa-T(6*xi*xi))/12) - u*u*u/(6*g)
		d = T(-kapr*xi*(aa-T(2*xi*xi))/12) - u*u*u*u/(24*g)
	default:
		bb := T(be1*(1+al1)) + T(be2*(1+al2))
		br := T(T(T(((x-a1)/l)*(be1+xr))+T(2*al1*be1))+T(((x-a2)/l)*(be2+xr))) + T(2*al2*be2)
		v, m = -kap, kap*xr
		t = kap * (bb - T(6*xr*xr)) / 12
		d = -kap * xr * br / 12
	}
	return factorsFromForce(b.w*c, l, e, i).response(v, m, t, d)
}

// SimpleTriangular integrates EI*y"=M for load w*x/span on a simple span. w uses force/length units; constructor checks inputs.
type SimpleTriangular[T Float] struct{ span, w T }

// NewSimpleTriangular applies w*x/span, total force w*span/2. Units: length and force/length. *InvalidInputError checks positive finite span, then finite w.
func NewSimpleTriangular[T Float](span, w T) (SimpleTriangular[T], error) {
	return checkedBeam(SimpleTriangular[T]{span, w}, checkPositive("span", span), checkFinite("w", w))
}

// Length returns span in length units; no errors.
func (b SimpleTriangular[T]) Length() T { return b.span }

// Reactions returns w*span/6 and w*span/3 in force units. Errors: *NoValueError for nonfinite results.
func (b SimpleTriangular[T]) Reactions() (Reactions[T], error) {
	f := b.w * b.span
	return Reactions[T]{ForceA: f / 6, ForceB: f / 3}.checked()
}

// At integrates EI*y"=M=w*L²*xi*(1-xi)*(1+xi)/6. Units: force, moment, radians, length; e force/length², i length⁴. Errors: *InvalidInputError for x,e,i in order, or *NoValueError.
func (b SimpleTriangular[T]) At(x, e, i T) (Response[T], error) {
	if err := checkAt(x, b.Length(), e, i); err != nil {
		return Response[T]{}, err
	}
	l := b.span
	xi, xr := x/l, (l-x)/l
	x2 := xi * xi
	return factorsFromForce(b.w*l, l, e, i).response((1-T(3*x2))/6, xi*xr*(1+xi)/6, -(T(7-T(30*x2))+T(15*x2*x2))/360, -xi*xr*(1+xi)*(7-T(3*x2))/360)
}

// Extremes uses moment position L/sqrt(3) and stationary deflection position L*sqrt(1-sqrt(8/15)). Units: moment and length. Errors: *InvalidInputError for e,i or *NoValueError.
func (b SimpleTriangular[T]) Extremes(e, i T) (Extremes[T], error) {
	if err := checkStiffness(e, i); err != nil {
		return Extremes[T]{}, err
	}
	l := b.span
	f := factorsFromForce(b.w*l, l, e, i)
	r3 := sqrt(T(3))
	q := sqrt(1 - sqrt(T(8)/T(15)))
	return Extremes[T]{Extreme[T]{f.moment / (9 * r3), l / r3}, Extreme[T]{f.deflection * (-q * (1 - q) * (1 + q) * (7 - T(3*q*q)) / 360), l * q}}.checked()
}
