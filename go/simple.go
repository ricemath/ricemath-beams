package beams

// SimplePoint integrates EI*y"=M for a downward force p at a on a simple span. Positions use length units, p force units. Constructor validates inputs.
type SimplePoint[T Float] struct{ span, a, p T }

// NewSimplePoint constructs p at a. Units: length for span,a; force for p. *InvalidInputError checks span>0, a in [0,span], then finite p.
func NewSimplePoint[T Float](span, a, p T) (SimplePoint[T], error) {
	return checkedBeam(SimplePoint[T]{span, a, p}, checkPositive("span", span), checkPosition("a", a, span), checkFinite("p", p))
}

// Length returns L=span in length units; no errors.
func (b SimplePoint[T]) Length() T { return b.span }

// Reactions returns Fa=p*(L-a)/L, Fb=p*a/L in force units; moments are zero. Errors: *NoValueError for nonfinite results.
func (b SimplePoint[T]) Reactions() (Reactions[T], error) {
	return Reactions[T]{ForceA: b.p * ((b.span - b.a) / b.span), ForceB: b.p * (b.a / b.span)}.checked()
}

// At integrates EI*y"=M using ratios and right-side shear at a. Units: force, moment, radians, length; e force/length², i length⁴. Errors: *InvalidInputError for x,e,i in order, or *NoValueError.
func (b SimplePoint[T]) At(x, e, i T) (Response[T], error) {
	l := b.span
	al, be, xi, xr := b.a/l, (l-b.a)/l, x/l, (l-x)/l
	ab2 := 2 * al * be
	var v, m, t, d T
	if x < b.a {
		dl := (b.a - x) / l
		v, m = be, be*xi
		t = -be * (T(al*(1+be)) - T(3*xi*xi)) / 6
		d = -be * xi * (T(dl*(al+xi)) + ab2) / 6
	} else {
		dr := (x - b.a) / l
		v, m = -al, al*xr
		t = al * (T(be*(1+al)) - T(3*xr*xr)) / 6
		d = -al * xr * (T(dr*(be+xr)) + ab2) / 6
	}
	return forceResponse(checkAt(x, l, e, i), factorsFromForce(b.p, l, e, i), [4]T{v, m, t, d})
}

// Extremes returns p*L*alpha*beta at a and stationary deflection from slope=0. Units: moment and length. Errors: *InvalidInputError for e,i or *NoValueError.
func (b SimplePoint[T]) Extremes(e, i T) (Extremes[T], error) {
	l := b.span
	al, be := b.a/l, (l-b.a)/l
	f := factorsFromForce(b.p, l, e, i)
	var d Extreme[T]
	if al >= be {
		q := sqrt(al * (1 + be) / 3)
		d = Extreme[T]{f.deflection * (-be * q * q * q / 3), l * q}
	} else {
		q := sqrt(be * (1 + al) / 3)
		d = Extreme[T]{f.deflection * (-al * q * q * q / 3), l * (1 - q)}
	}
	return stiffnessExtremes(checkStiffness(e, i), Extremes[T]{Extreme[T]{f.moment * (al * be), b.a}, d})
}

// SimpleUniform has M=w*L²*xi*(1-xi)/2 on a simple span. w uses force/length units. Constructor validates inputs.
type SimpleUniform[T Float] struct{ span, w T }

// NewSimpleUniform constructs load w over span. Units: length and force/length. *InvalidInputError checks positive finite span then finite w.
func NewSimpleUniform[T Float](span, w T) (SimpleUniform[T], error) {
	return checkedBeam(SimpleUniform[T]{span, w}, checkPositive("span", span), checkFinite("w", w))
}

// Length returns L=span in length units; no errors.
func (b SimpleUniform[T]) Length() T { return b.span }

// Reactions returns Fa=Fb=w*L/2 in force units, zero moments. Errors: *NoValueError for nonfinite results.
func (b SimpleUniform[T]) Reactions() (Reactions[T], error) {
	half := b.w * b.span / 2
	return Reactions[T]{ForceA: half, ForceB: half}.checked()
}

// At integrates EI*y"=M=w*L²*xi*(1-xi)/2. Units: force, moment, radians, length; e force/length², i length⁴. Errors: *InvalidInputError for x,e,i in order, or *NoValueError.
func (b SimpleUniform[T]) At(x, e, i T) (Response[T], error) {
	l := b.span
	xi, xr := x/l, (l-x)/l
	q := xi * xr
	return forceResponse(checkAt(x, l, e, i), factorsFromForce(b.w*l, l, e, i), [4]T{(xr - xi) / 2, q / 2, -(xr - xi) * (1 + T(2*q)) / 24, -q * (1 + q) / 24})
}

// Extremes returns w*L²/8 and -5*w*L⁴/(384*e*i) at L/2 using ratio factors. Units: moment and length. Errors: *InvalidInputError for e,i or *NoValueError.
func (b SimpleUniform[T]) Extremes(e, i T) (Extremes[T], error) {
	f := factorsFromForce(b.w*b.span, b.span, e, i)
	mid := b.span / 2
	return stiffnessExtremes(checkStiffness(e, i), Extremes[T]{Extreme[T]{f.moment / 8, mid}, Extreme[T]{f.deflection * (-5) / 384, mid}})
}

func forceResponse[T Float](err error, f factors[T], y [4]T) (Response[T], error) {
	r, resultErr := f.response(y[0], y[1], y[2], y[3])
	return checkedBeam(r, err, resultErr)
}

func stiffnessExtremes[T Float](err error, r Extremes[T]) (Extremes[T], error) {
	value, resultErr := r.checked()
	return checkedBeam(value, err, resultErr)
}
