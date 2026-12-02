package beams

// FixedPoint has EI*y"=M under force p at a, with y=slope=0 at both ends.
// p has force units; positions have length units. Constructor checks inputs.
type FixedPoint[T Float] struct{ span, a, p T }

// NewFixedPoint constructs a fixed span with a point load p at a.
// *InvalidInputError checks positive finite span, a in [0,span], then finite p.
// Positions have length units; p has force units.
func NewFixedPoint[T Float](span, a, p T) (FixedPoint[T], error) {
	if err := checkPositive("span", span); err != nil {
		return FixedPoint[T]{}, err
	}
	if err := checkPosition("a", a, span); err != nil {
		return FixedPoint[T]{}, err
	}
	if err := checkFinite("p", p); err != nil {
		return FixedPoint[T]{}, err
	}
	return FixedPoint[T]{span, a, p}, nil
}

// Length returns L=span in length units; no errors.
func (b FixedPoint[T]) Length() T { return b.span }

// Reactions returns Fa=p*beta²*(1+2*alpha), Ma=-p*L*alpha*beta² and mirrored B values.
// alpha=a/L, beta=1-alpha. Units: force, moment. Errors: *NoValueError.
func (b FixedPoint[T]) Reactions() (Reactions[T], error) {
	al, be := b.a/b.span, (b.span-b.a)/b.span
	m := b.p * b.span
	return Reactions[T]{b.p * (be * be * (1 + T(2*al))), b.p * (al * al * (1 + T(2*be))), m * (-al * be * be), m * (-al * al * be)}.checked()
}

// At integrates EI*y"=M on either side of a, using ratio factors.
// Units: force, moment, radians, length; e force/length², i length⁴.
// Errors: *InvalidInputError for x,e,i in order, or *NoValueError.
func (b FixedPoint[T]) At(x, e, i T) (Response[T], error) {
	l := b.span
	if err := checkAt(x, l, e, i); err != nil {
		return Response[T]{}, err
	}
	al, be := b.a/l, (l-b.a)/l
	xi, xr := x/l, (l-x)/l
	var v, m, t, d T
	if x < b.a {
		dl, b2 := (b.a-x)/l, be*be
		v, m = b2*(1+T(2*al)), -b2*(dl-T(2*al*xi))
		t, d = -b2*xi*(T(2*al*xr)-xi)/2, -b2*xi*xi*(T(2*al*xr)+dl)/6
	} else {
		dr, a2 := (x-b.a)/l, al*al
		v, m = -a2*(1+T(2*be)), -a2*(dr-T(2*be*xr))
		t, d = a2*xr*(T(2*be*xi)-xr)/2, -a2*xr*xr*(T(2*be*xi)+dr)/6
	}
	return factorsFromForce(b.p, l, e, i).response(v, m, t, d)
}

// Extremes returns the larger support moment and stationary deflection from slope=0.
// Value units: moment and length. Errors: *InvalidInputError for e,i or *NoValueError.
func (b FixedPoint[T]) Extremes(e, i T) (Extremes[T], error) {
	if err := checkStiffness(e, i); err != nil {
		return Extremes[T]{}, err
	}
	l := b.span
	f := factorsFromForce(b.p, l, e, i)
	al, be := b.a/l, (l-b.a)/l
	var mv, mx, dv, dx T
	if al <= be {
		mv, mx = f.moment*(-al*be*be), 0
	} else {
		mv, mx = f.moment*(-al*al*be), l
	}
	if al >= be {
		q := 2 * al / (1 + T(2*al))
		dv, dx = f.deflection*(-al*be*be*q*q/6), l*q
	} else {
		q := 2 * be / (1 + T(2*be))
		dv, dx = f.deflection*(-al*al*be*q*q/6), l*(1-q)
	}
	return Extremes[T]{Moment: Extreme[T]{mv, mx}, Deflection: Extreme[T]{dv, dx}}.checked()
}

// FixedUniform has M=w*L²*(-1+6*x/L*(1-x/L))/12, fixed at both ends.
// w has force/length units; constructor checks inputs.
type FixedUniform[T Float] struct{ span, w T }

// NewFixedUniform constructs load w on the entire span (length units; w force/length).
// *InvalidInputError checks positive finite span, then finite w.
func NewFixedUniform[T Float](span, w T) (FixedUniform[T], error) {
	if err := checkPositive("span", span); err != nil {
		return FixedUniform[T]{}, err
	}
	if err := checkFinite("w", w); err != nil {
		return FixedUniform[T]{}, err
	}
	return FixedUniform[T]{span, w}, nil
}

// Length returns L=span in length units; no errors.
func (b FixedUniform[T]) Length() T { return b.span }

// Reactions returns Fa=Fb=w*L/2, Ma=Mb=-w*L²/12, in force and moment units.
// Errors: *NoValueError for nonfinite results.
func (b FixedUniform[T]) Reactions() (Reactions[T], error) {
	f := b.w * b.span
	half, end := f/2, -(f*b.span)/12
	return Reactions[T]{half, half, end, end}.checked()
}

// At integrates EI*y"=M with fixed ends, using ratio factors.
// Units: force, moment, radians, length; e force/length², i length⁴.
// Errors: *InvalidInputError for x,e,i in order, or *NoValueError.
func (b FixedUniform[T]) At(x, e, i T) (Response[T], error) {
	l := b.span
	if err := checkAt(x, l, e, i); err != nil {
		return Response[T]{}, err
	}
	xi, xr := x/l, (l-x)/l
	q := xi * xr
	return factorsFromForce(b.w*l, l, e, i).response((xr-xi)/2, -(1-T(6*q))/12, -q*(xr-xi)/12, -q*q/24)
}

// Extremes returns -w*L²/12 at zero and -w*L⁴/(384*e*i) at L/2, using ratio factors.
// Value units: moment and length. Errors: *InvalidInputError for e,i or *NoValueError.
func (b FixedUniform[T]) Extremes(e, i T) (Extremes[T], error) {
	if err := checkStiffness(e, i); err != nil {
		return Extremes[T]{}, err
	}
	f := factorsFromForce(b.w*b.span, b.span, e, i)
	return Extremes[T]{Moment: Extreme[T]{-f.moment / 12, 0}, Deflection: Extreme[T]{-f.deflection / 384, b.span / 2}}.checked()
}

// FixedPartialUniform integrates point-load shapes over [a1,a2] with intensity w.
// Both ends are fixed; w has force/length units. Constructor checks inputs.
type FixedPartialUniform[T Float] struct{ span, a1, a2, w T }

// NewFixedPartialUniform constructs total load w*(a2-a1). Positions have length units,
// w force/length. *InvalidInputError checks span,a1,a2,a2>a1, then finite w.
func NewFixedPartialUniform[T Float](span, a1, a2, w T) (FixedPartialUniform[T], error) {
	if err := checkPositive("span", span); err != nil {
		return FixedPartialUniform[T]{}, err
	}
	if err := checkPosition("a1", a1, span); err != nil {
		return FixedPartialUniform[T]{}, err
	}
	if err := checkPosition("a2", a2, span); err != nil {
		return FixedPartialUniform[T]{}, err
	}
	if a2 <= a1 {
		return FixedPartialUniform[T]{}, invalid("a2", "must be greater than a1")
	}
	if err := checkFinite("w", w); err != nil {
		return FixedPartialUniform[T]{}, err
	}
	return FixedPartialUniform[T]{span, a1, a2, w}, nil
}

func (b FixedPartialUniform[T]) right(p, q, x T, mirrored bool) [4]T {
	l := b.span
	ratio := func(left, right T) T {
		if mirrored {
			return left / l
		}
		return right / l
	}
	b0, b1 := ratio(q, l-p), ratio(p, l-q)
	a0, delta := ratio(l-q, p), ratio(x-q, p-x)
	z, r := ratio(l-x, x), ratio(x, l-x)
	g := (q - p) / l
	mean := (T(T(b0*b0)+T(b0*b1)) + T(b1*b1)) / 3
	h := (T(T(b0*b0)+T(2*b0*b1)) + T(3*b1*b1)) / 12
	a, d := T(a0*mean)+T(g*h), T(delta*mean)+T(g*h)
	return [4]T{mean + T(2*a), T(2*z*a) - d, -z * (T(2*r*a) - T(z*mean)) / 2, -z * z * (T(2*r*a) + d) / 6}
}

// Length returns L=span in length units; no errors.
func (b FixedPartialUniform[T]) Length() T { return b.span }

// Reactions integrates fixed-point reactions over [a1,a2], in force and moment units.
// Errors: *NoValueError for nonfinite results.
func (b FixedPartialUniform[T]) Reactions() (Reactions[T], error) {
	l := b.span
	a, c := b.right(b.a1, b.a2, 0, false), b.right(b.a1, b.a2, l, true)
	f := b.w * (b.a2 - b.a1)
	return Reactions[T]{f * a[0], f * c[0], (f * l) * a[1], (f * l) * c[1]}.checked()
}

// At integrates fixed-point shapes, splitting at x and reflecting the left interval.
// Units: force, moment, radians, length; e force/length², i length⁴.
// Errors: *InvalidInputError for x,e,i in order, or *NoValueError.
func (b FixedPartialUniform[T]) At(x, e, i T) (Response[T], error) {
	l := b.span
	if err := checkAt(x, l, e, i); err != nil {
		return Response[T]{}, err
	}
	width := b.a2 - b.a1
	var shape [4]T
	if x < b.a2 {
		p := b.a1
		if x > b.a1 {
			p = x
		}
		y := b.right(p, b.a2, x, false)
		fraction := (b.a2 - p) / width
		for j, v := range y {
			shape[j] = fraction * v
		}
	}
	if x > b.a1 {
		q := b.a2
		if x < b.a2 {
			q = x
		}
		y := b.right(b.a1, q, x, true)
		fraction := (q - b.a1) / width
		for j, v := range y {
			sign := T(1)
			if j == 0 || j == 2 {
				sign = -1
			}
			shape[j] += T(sign * fraction * v)
		}
	}
	return factorsFromForce(b.w*width, l, e, i).response(shape[0], shape[1], shape[2], shape[3])
}
