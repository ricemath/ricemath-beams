package beams

// CantileverEndCouple has M=-m, V=0 and EI*y"=M, fixed at x=0.
// m has force*length units; use NewCantileverEndCouple to check inputs.
type CantileverEndCouple[T Float] struct{ length, m T }

// NewCantileverEndCouple constructs M=-m. Length has length units and m moment units.
// It returns *InvalidInputError for nonpositive/nonfinite length, then nonfinite m.
func NewCantileverEndCouple[T Float](length, m T) (CantileverEndCouple[T], error) {
	if err := checkPositive("length", length); err != nil {
		return CantileverEndCouple[T]{}, err
	}
	if err := checkFinite("m", m); err != nil {
		return CantileverEndCouple[T]{}, err
	}
	return CantileverEndCouple[T]{length, m}, nil
}

// Length returns L in length units; no errors.
func (b CantileverEndCouple[T]) Length() T { return b.length }

// Reactions returns MomentA=-m in moment units, zero forces; *NoValueError on overflow.
func (b CantileverEndCouple[T]) Reactions() (Reactions[T], error) {
	return Reactions[T]{MomentA: -b.m}.checked()
}

// At returns V=0, M=-m, slope=-m*x/(e*i), y=-m*x*x/(2*e*i), using ratio factors.
// Units: force, moment, radians, length; e is force/length², i length⁴.
// Errors: *InvalidInputError in x,e,i order, or *NoValueError for nonfinite results.
func (b CantileverEndCouple[T]) At(x, e, i T) (Response[T], error) {
	if err := checkAt(x, b.length, e, i); err != nil {
		return Response[T]{}, err
	}
	xi := x / b.length
	return factorsFromMoment(b.m, b.length, e, i).response(0, -1, -xi, -xi*xi/2)
}

// Extremes returns M=-m at zero and y=-m*L²/(2*e*i) at L, using ratio factors.
// Value units are moment and length. Errors: *InvalidInputError for e then i, or *NoValueError.
func (b CantileverEndCouple[T]) Extremes(e, i T) (Extremes[T], error) {
	if err := checkStiffness(e, i); err != nil {
		return Extremes[T]{}, err
	}
	f := factorsFromMoment(b.m, b.length, e, i)
	return Extremes[T]{Moment: Extreme[T]{-f.moment, 0}, Deflection: Extreme[T]{-f.deflection / 2, b.length}}.checked()
}
