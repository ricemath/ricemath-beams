package beams

// NodeSupport is the support at one node of a continuous beam.
type NodeSupport int

// The node supports.
const (
	// NodeFree has no support: the node can deflect and turn.
	NodeFree NodeSupport = iota
	// NodePinned holds the deflection; the node can turn.
	NodePinned
	// NodeFixed holds the deflection and the slope.
	NodeFixed
)

// StiffnessSpan is one span with its stiffness and loads. Length, E and I are finite and above 0 in
// consistent units; load positions are from the left node of the span.
type StiffnessSpan[T Float] struct {
	Length, E, I T
	Loads        []Load[T]
}

// SpanSolution holds the end forces and moments (Ends) and the node deflections and slopes of one span.
// Deflection is upward positive and slope counterclockwise positive.
type SpanSolution[T Float] struct {
	Ends                Reactions[T]
	DeflectionA, SlopeA T
	DeflectionB, SlopeB T
}

type (
	stVec[T Float] [2]T
	stMat[T Float] [2][2]T
)

func stMul[T Float](m stMat[T], v stVec[T]) stVec[T] {
	return stVec[T]{T(m[0][0]*v[0]) + T(m[0][1]*v[1]), T(m[1][0]*v[0]) + T(m[1][1]*v[1])}
}

func stProduct[T Float](m, n stMat[T]) stMat[T] {
	p := stMul(m, stVec[T]{n[0][0], n[1][0]})
	q := stMul(m, stVec[T]{n[0][1], n[1][1]})
	return stMat[T]{{p[0], q[0]}, {p[1], q[1]}}
}

func stTranspose[T Float](m stMat[T]) stMat[T] {
	return stMat[T]{{m[0][0], m[1][0]}, {m[0][1], m[1][1]}}
}

// stInverse inverts a positive definite matrix by elimination (no determinant, which can overflow).
func stInverse[T Float](m stMat[T]) stMat[T] {
	p := 1 / m[0][0]
	l := m[1][0] * p
	q := 1 / (m[1][1] - T(l*m[0][1]))
	u := p * m[0][1]
	return stMat[T]{{p + T(T(u*q)*l), -T(u * q)}, {-T(q * l), q}}
}

func stHeld(s NodeSupport) [2]bool { return [2]bool{s != NodeFree, s == NodeFixed} }

func stMask[T Float](m *stMat[T], rows, cols [2]bool) {
	for r := range m {
		for c := range m[r] {
			if rows[r] || cols[c] {
				m[r][c] = 0
			}
		}
	}
}

func stPivot[T Float](d stMat[T], r *stVec[T], support NodeSupport) stMat[T] {
	h := stHeld(support)
	stMask(&d, h, h)
	for k := range h {
		if h[k] {
			d[k][k] = 1
			r[k] = 0
		}
	}
	return stInverse(d)
}

func stElement[T Float](s StiffnessSpan[T]) [3]stMat[T] {
	l := s.Length
	unit := s.E * (s.I / l)
	c, d := 4*unit, 2*unit
	b := 6 * unit / l
	a := 12 * unit / l / l
	return [3]stMat[T]{{{a, b}, {b, c}}, {{-a, b}, {-b, d}}, {{a, -b}, {-b, c}}}
}

func stFixedEnd[T Float](s StiffnessSpan[T]) (Reactions[T], error) {
	b, err := NewLoadedBeam(s.Length, SupportsFixedFixed, s.Loads)
	if err != nil {
		return Reactions[T]{}, err
	}
	return b.Reactions()
}

func firstError(errs ...error) error {
	for _, err := range errs {
		if err != nil {
			return err
		}
	}
	return nil
}

func stCheck[T Float](spans []StiffnessSpan[T], supports []NodeSupport) error {
	if len(spans) == 0 {
		return invalid("spans", "must contain at least one span")
	}
	for _, s := range spans {
		if err := firstError(checkPositive("spans", s.Length), checkPositive("spans", s.E), checkPositive("spans", s.I)); err != nil {
			return err
		}
		if _, err := NewLoadedBeam(s.Length, SupportsFixedFixed, s.Loads); err != nil {
			return invalid("spans", "a load is not valid")
		}
	}
	if err := checkLen("supports", supports, len(spans)+1); err != nil {
		return err
	}
	held := 0
	fixed := false
	for _, s := range supports {
		if s != NodeFree {
			held++
		}
		fixed = fixed || s == NodeFixed
	}
	if fixed || held >= 2 {
		return nil
	}
	return invalid("supports", "the beam is a mechanism: fix one node or support two nodes")
}

type stRow[T Float] struct {
	inv stMat[T]
	r   stVec[T]
	k12 stMat[T]
}

// stDisplacements gives the node displacements [v, slope] of the left and right end of each span.
func stDisplacements[T Float](spans []StiffnessSpan[T], supports []NodeSupport) ([][2]stVec[T], error) {
	n := len(spans)
	rows := make([]stRow[T], n)
	var carry stMat[T]
	var rhs stVec[T]
	for q, s := range spans {
		left, right := supports[q], supports[q+1]
		el := stElement(s)
		k11, k12, k22 := el[0], el[1], el[2]
		f, err := stFixedEnd(s)
		if err != nil {
			return nil, err
		}
		d := carry
		for a := range d {
			for b := range d[a] {
				d[a][b] += k11[a][b]
			}
		}
		r := stVec[T]{rhs[0] - f.ForceA, rhs[1] + f.MomentA}
		inv := stPivot(d, &r, left)
		stMask(&k12, stHeld(left), stHeld(right))
		g := stProduct(stTranspose(k12), inv)
		u := stProduct(g, k12)
		carry = stMat[T]{{k22[0][0] - u[0][0], k22[0][1] - u[0][1]}, {k22[1][0] - u[1][0], k22[1][1] - u[1][1]}}
		y := stMul(g, r)
		rhs = stVec[T]{-f.ForceB - y[0], -f.MomentB - y[1]}
		rows[q] = stRow[T]{inv, r, k12}
	}
	inv := stPivot(carry, &rhs, supports[n])
	next := stMul(inv, rhs)
	out := make([][2]stVec[T], n)
	for q := n - 1; q >= 0; q-- {
		row := rows[q]
		u := stMul(row.k12, next)
		here := stMul(row.inv, stVec[T]{row.r[0] - u[0], row.r[1] - u[1]})
		out[q] = [2]stVec[T]{here, next}
		next = here
	}
	return out, nil
}

func stSolution[T Float](s StiffnessSpan[T], left, right stVec[T]) (SpanSolution[T], error) {
	el := stElement(s)
	k11, k12, k22 := el[0], el[1], el[2]
	a, b := stMul(k11, left), stMul(k12, right)
	c, d := stMul(stTranspose(k12), left), stMul(k22, right)
	shear := a[0] + b[0]
	f, err := stFixedEnd(s)
	if err != nil {
		return SpanSolution[T]{}, err
	}
	ends, err := Reactions[T]{f.ForceA + shear, f.ForceB - shear, f.MomentA - (a[1] + b[1]), f.MomentB + (c[1] + d[1])}.checked()
	if err != nil {
		return SpanSolution[T]{}, err
	}
	for _, v := range [4]T{left[0], left[1], right[0], right[1]} {
		if !isFinite(v) {
			return SpanSolution[T]{}, noValue()
		}
	}
	return SpanSolution[T]{ends, left[0], left[1], right[0], right[1]}, nil
}

// StiffnessSolve solves a continuous beam by the direct stiffness method with the cubic Euler-Bernoulli
// element: end forces, end moments and node displacements of every span. supports has one entry per node
// (len(spans)+1). Units: any consistent set; signs S1 to S7. Errors, in order: InvalidInputError named
// spans (none, or a bad length, e, i or load), LengthMismatchError named supports, InvalidInputError named
// supports (mechanism), NoValueError for a result that is not finite.
func StiffnessSolve[T Float](spans []StiffnessSpan[T], supports []NodeSupport) ([]SpanSolution[T], error) {
	if err := stCheck(spans, supports); err != nil {
		return nil, err
	}
	nodes, err := stDisplacements(spans, supports)
	if err != nil {
		return nil, err
	}
	out := make([]SpanSolution[T], len(spans))
	for q, s := range spans {
		if out[q], err = stSolution(s, nodes[q][0], nodes[q][1]); err != nil {
			return nil, err
		}
	}
	return out, nil
}

// StiffnessAt evaluates one span of the beam that StiffnessSolve solves. span is zero-based; x is from the
// left node of that span. At a point force the shear, and at a couple the moment, is the value on the
// right side. Errors as StiffnessSolve, then InvalidInputError named span or x, then NoValueError.
func StiffnessAt[T Float](spans []StiffnessSpan[T], supports []NodeSupport, span int, x T) (Response[T], error) {
	if err := stCheck(spans, supports); err != nil {
		return Response[T]{}, err
	}
	if span < 0 || span >= len(spans) {
		return Response[T]{}, invalid("span", "must be less than the span count")
	}
	s := spans[span]
	if err := checkPosition("x", x, s.Length); err != nil {
		return Response[T]{}, err
	}
	nodes, err := stDisplacements(spans, supports)
	if err != nil {
		return Response[T]{}, err
	}
	left, right := nodes[span][0], nodes[span][1]
	end, err := stSolution(s, left, right)
	if err != nil {
		return Response[T]{}, err
	}
	fixed, err := NewLoadedBeam(s.Length, SupportsFixedFixed, s.Loads)
	if err != nil {
		return Response[T]{}, err
	}
	base, err := fixed.At(x, s.E, s.I)
	if err != nil {
		return Response[T]{}, err
	}
	loadEnds, err := fixed.Reactions()
	if err != nil {
		return Response[T]{}, err
	}
	shear := end.Ends.ForceA - loadEnds.ForceA
	moment := end.Ends.MomentA - loadEnds.MomentA
	v1, t1, v2, t2 := left[0], left[1], right[0], right[1]
	l := s.Length
	r := x / l
	q := 1 - r
	deflection := T(T(v1*q)*q)*(1+2*r) + T(T(T(t1*l)*r)*q)*q + T(T(v2*r)*r)*(3-2*r) - T(T(T(t2*l)*r)*r)*q
	slope := T(T(6*r)*q)*((v2-v1)/l) + T(t1*q)*(1-3*r) - T(t2*r)*(2-3*r)
	return Response[T]{
		base.Shear + shear,
		base.Moment + moment + T(shear*x),
		base.Slope + slope,
		base.Deflection + deflection,
	}.checked()
}
