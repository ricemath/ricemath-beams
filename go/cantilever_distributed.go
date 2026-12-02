package beams

// CantileverPartialUniform has V=w*(a2-max(x,a1)), M=-w*(a2-x)²/2 within the load. It is fixed at zero; w has force/length units. Constructor checks inputs.
type CantileverPartialUniform[T Float] struct{ length, a1, a2, w T }

// NewCantileverPartialUniform constructs a load w on [a1,a2], with total w*(a2-a1). Positions have length units, w force/length. *InvalidInputError checks length,a1,a2, a2>a1, then finite w, in that order.
func NewCantileverPartialUniform[T Float](length, a1, a2, w T) (CantileverPartialUniform[T], error) {
	if err := checkPartial("length", length, a1, a2, w); err != nil {
		return CantileverPartialUniform[T]{}, err
	}
	return CantileverPartialUniform[T]{length, a1, a2, w}, nil
}

func cpuParts[T Float](l, a1, a2 T) (g, kap, t1, d1, t2, d2 T) {
	al1, al2, g := a1/l, a2/l, (a2-a1)/l
	kap = (al1 + al2) / 2
	t1 = -al1 * al2 / 2
	d1 = -al1 * al1 * (T(2*kap) + g/2) / 6
	t2 = t1 - g*g/6
	d2 = T(d1+T(t1*g)) - g*g*g/8
	return g, kap, t1, d1, t2, d2
}

// Length returns L in length units; no errors.
func (b CantileverPartialUniform[T]) Length() T { return b.length }

// Reactions returns F=w*(a2-a1), MomentA=-F*(a1+a2)/2 in force and moment units. It returns *NoValueError for nonfinite results.
func (b CantileverPartialUniform[T]) Reactions() (Reactions[T], error) {
	f := b.w * (b.a2 - b.a1)
	return Reactions[T]{ForceA: f, MomentA: -(f * ((b.a1 + b.a2) / 2))}.checked()
}

// At integrates EI*y"=M piecewise from y(0)=slope(0)=0 using ratio factors. Units: force, moment, radians, length; e force/length², i length⁴. Errors: *InvalidInputError for x,e,i in order, or *NoValueError.
func (b CantileverPartialUniform[T]) At(x, e, i T) (Response[T], error) {
	l := b.length
	if err := checkAt(x, l, e, i); err != nil {
		return Response[T]{}, err
	}
	g, kap, t1, d1, t2, d2 := cpuParts(l, b.a1, b.a2)
	xi := x / l
	var v, m, t, d T
	switch {
	case x < b.a1:
		dk := ((b.a1 - x) + (b.a2 - x)) / (2 * l)
		v, m, t, d = 1, -dk, -xi*(kap+dk)/2, -xi*xi*(T(2*kap)+dk)/6
	case x <= b.a2:
		u, r := (x-b.a1)/l, (b.a2-x)/l
		v, m = r/g, -r*r/(2*g)
		t = t1 - u*(T(T(g*g)+T(g*r))+T(r*r))/(6*g)
		d = T(d1+T(t1*u)) - u*u*(T(T(3*g*g)+T(2*g*r))+T(r*r))/(24*g)
	default:
		v, m, t, d = 0, 0, t2, d2+T(t2*((x-b.a2)/l))
	}
	return factorsFromForce(b.w*(b.a2-b.a1), l, e, i).response(v, m, t, d)
}

// Extremes returns M=-F*(a1+a2)/2 at zero and integrated y at L. Value units: moment and length. Errors: *InvalidInputError for e,i or *NoValueError.
func (b CantileverPartialUniform[T]) Extremes(e, i T) (Extremes[T], error) {
	if err := checkStiffness(e, i); err != nil {
		return Extremes[T]{}, err
	}
	l := b.length
	f := factorsFromForce(b.w*(b.a2-b.a1), l, e, i)
	_, kap, _, _, t2, d2 := cpuParts(l, b.a1, b.a2)
	return Extremes[T]{Moment: Extreme[T]{f.moment * -kap, 0}, Deflection: Extreme[T]{f.deflection * (d2 + T(t2*((l-b.a2)/l))), l}}.checked()
}

// CantileverTriangular has load w*(1-x/L), M=-w*(L-x)³/(6*L), fixed at zero. w has force/length units; constructor checks inputs.
type CantileverTriangular[T Float] struct{ length, w T }

// NewCantileverTriangular constructs load w*(1-x/length). Length has length units, w force/length. *InvalidInputError checks positive finite length, then finite w.
func NewCantileverTriangular[T Float](length, w T) (CantileverTriangular[T], error) {
	if err := checkPositive("length", length); err != nil {
		return CantileverTriangular[T]{}, err
	}
	if err := checkFinite("w", w); err != nil {
		return CantileverTriangular[T]{}, err
	}
	return CantileverTriangular[T]{length, w}, nil
}

// Length returns L in length units; no errors.
func (b CantileverTriangular[T]) Length() T { return b.length }

// Reactions returns ForceA=w*L/2 and MomentA=-w*L²/6, in force and moment units. It returns *NoValueError for nonfinite results.
func (b CantileverTriangular[T]) Reactions() (Reactions[T], error) {
	f := b.w * b.length
	return Reactions[T]{ForceA: f / 2, MomentA: -(f * b.length) / 6}.checked()
}

// At integrates EI*y"=M=-w*(L-x)³/(6*L), using ratio factors. Units: force, moment, radians, length; e force/length², i length⁴. Errors: *InvalidInputError for x,e,i in order, or *NoValueError.
func (b CantileverTriangular[T]) At(x, e, i T) (Response[T], error) {
	l := b.length
	if err := checkAt(x, l, e, i); err != nil {
		return Response[T]{}, err
	}
	xi, xr := x/l, (l-x)/l
	r2 := xr * xr
	return factorsFromForce(b.w*l, l, e, i).response(r2/2, -r2*xr/6, -xi*(1+xr)*(1+r2)/24, -xi*xi*(T(T(4+T(3*xr))+T(2*r2))+T(r2*xr))/120)
}

// Extremes returns -w*L²/6 at zero and -w*L⁴/(30*e*i) at L using ratio factors. Value units: moment and length. Errors: *InvalidInputError for e,i or *NoValueError.
func (b CantileverTriangular[T]) Extremes(e, i T) (Extremes[T], error) {
	if err := checkStiffness(e, i); err != nil {
		return Extremes[T]{}, err
	}
	f := factorsFromForce(b.w*b.length, b.length, e, i)
	return Extremes[T]{Moment: Extreme[T]{-f.moment / 6, 0}, Deflection: Extreme[T]{-f.deflection / 30, b.length}}.checked()
}

// checkPartial preserves the shared constructor validation order and error names.
func checkPartial[T Float](name string, length, a1, a2, w T) error {
	if err := checkPositive(name, length); err != nil {
		return err
	}
	if err := checkPosition("a1", a1, length); err != nil {
		return err
	}
	if err := checkPosition("a2", a2, length); err != nil {
		return err
	}
	if a2 <= a1 {
		return invalid("a2", "must be greater than a1")
	}
	if err := checkFinite("w", w); err != nil {
		return err
	}
	return nil
}
