package beams

func checkSpans[T Float](spans []SpanLoad[T]) error {
	if len(spans) == 0 {
		return invalid("spans", "must contain at least one span")
	}
	for _, s := range spans {
		for _, err := range []error{checkPositive("spans", s.Length), checkFinite("spans", s.W), checkFinite("spans", s.P), checkPosition("spans", s.A, s.Length)} {
			if err != nil {
				return err
			}
		}
	}
	return nil
}

// ContinuousSpanEnds solves M[q-1]*L[q-1]+2*M[q]*(L[q-1]+L[q])+M[q+1]*L[q]=-(tr[q-1]+tl[q]) with zero outer moments. Units: lengths, W force/length, P force; results moment and force. Errors: InvalidInputError named spans, or NoValueError for nonfinite results. The solver forms L³; prefer float64.
func ContinuousSpanEnds[T Float](spans []SpanLoad[T]) ([]SpanEnds[T], error) {
	if err := checkSpans(spans); err != nil {
		return nil, err
	}
	n := len(spans)
	tl, tr, ms := make([]T, n), make([]T, n), make([]T, n+1)
	for q, s := range spans {
		l, w, p, a := s.Length, s.W, s.P, s.A
		b := l - a
		u := w * l * l * l / 4
		tl[q] = u + T(p*a*b*(l+b)/l)
		tr[q] = u + T(p*a*b*(l+a)/l)
	}
	continuousMoments(spans, tl, tr, ms)
	ends := make([]SpanEnds[T], n)
	for q, s := range spans {
		ml, mr := ms[q], ms[q+1]
		g := (mr - ml) / s.Length
		sl := T(T(s.W*s.Length/2)+T(s.P*((s.Length-s.A)/s.Length))) + g
		sr := -(T(s.W*s.Length/2) + T(s.P*(s.A/s.Length))) + g
		if !isFinite(ml) || !isFinite(mr) || !isFinite(sl) || !isFinite(sr) {
			return nil, &NoValueError{Reason: "nonfinite span end result"}
		}
		ends[q] = SpanEnds[T]{ml, mr, sl, sr}
	}
	return ends, nil
}

func continuousMoments[T Float](spans []SpanLoad[T], tl, tr, ms []T) {
	n := len(spans)
	if n < 2 {
		return
	}
	diag, rhs := make([]T, n), make([]T, n)
	for q := 1; q < n; q++ {
		diag[q-1] = 2 * (spans[q-1].Length + spans[q].Length)
		rhs[q-1] = -(tr[q-1] + tl[q])
	}
	for q := 1; q < n-1; q++ {
		f := spans[q].Length / diag[q-1]
		diag[q] -= T(f * spans[q].Length)
		rhs[q] -= T(f * rhs[q-1])
	}
	ms[n-1] = rhs[n-2] / diag[n-2]
	for q := n - 3; q >= 0; q-- {
		ms[q+1] = (rhs[q] - T(spans[q+1].Length*ms[q+2])) / diag[q]
	}
}

type spanBeam[T Float] struct {
	uniform SimpleUniform[T]
	point   SimplePoint[T]
	moments SimpleEndMoments[T]
}

func newSpanBeam[T Float](s SpanLoad[T], end SpanEnds[T]) (spanBeam[T], error) {
	u, err := NewSimpleUniform(s.Length, s.W)
	if err != nil {
		return spanBeam[T]{}, err
	}
	p, err := NewSimplePoint(s.Length, s.A, s.P)
	if err != nil {
		return spanBeam[T]{}, err
	}
	m, err := NewSimpleEndMoments(s.Length, end.MomentLeft, end.MomentRight)
	return spanBeam[T]{u, p, m}, err
}

func (b spanBeam[T]) Length() T { return b.uniform.Length() }
func (b spanBeam[T]) Reactions() (Reactions[T], error) {
	u, err := b.uniform.Reactions()
	if err != nil {
		return Reactions[T]{}, err
	}
	p, err := b.point.Reactions()
	if err != nil {
		return Reactions[T]{}, err
	}
	m, err := b.moments.Reactions()
	return Reactions[T]{u.ForceA + p.ForceA + m.ForceA, u.ForceB + p.ForceB + m.ForceB, u.MomentA + p.MomentA + m.MomentA, u.MomentB + p.MomentB + m.MomentB}, err
}

func (b spanBeam[T]) At(x, e, i T) (Response[T], error) {
	u, err := b.uniform.At(x, e, i)
	if err != nil {
		return Response[T]{}, err
	}
	p, err := b.point.At(x, e, i)
	if err != nil {
		return Response[T]{}, err
	}
	m, err := b.moments.At(x, e, i)
	if err != nil {
		return Response[T]{}, err
	}
	return Response[T]{u.Shear + p.Shear + m.Shear, u.Moment + p.Moment + m.Moment, u.Slope + p.Slope + m.Slope, u.Deflection + p.Deflection + m.Deflection}.checked()
}

// ContinuousAt adds uniform, point and end-moment solutions of EI*y"=M. x is local to span. Units: e force/length², i length⁴; response force, moment, radians, length. Errors: InvalidInputError for spans, span, x, e, i in order; NoValueError for overflow.
func ContinuousAt[T Float](spans []SpanLoad[T], span int, x, e, i T) (Response[T], error) {
	if err := checkSpans(spans); err != nil {
		return Response[T]{}, err
	}
	if span < 0 || span >= len(spans) {
		return Response[T]{}, invalid("span", "must be less than the span count")
	}
	s := spans[span]
	if err := checkAt(x, s.Length, e, i); err != nil {
		return Response[T]{}, err
	}
	ends, err := ContinuousSpanEnds(spans)
	if err != nil {
		return Response[T]{}, err
	}
	b, err := newSpanBeam(s, ends[span])
	if err != nil {
		return Response[T]{}, err
	}
	return b.At(x, e, i)
}

// ContinuousExtremes solves the three-moment equation then searches each span over 64 panels and 200-step bisections. Units: e force/length², i length⁴; results moment, deflection and local lengths. Errors: InvalidInputError for spans,e,i in order; NoValueError for overflow.
func ContinuousExtremes[T Float](spans []SpanLoad[T], e, i T) ([]Extremes[T], error) {
	if err := checkSpans(spans); err != nil {
		return nil, err
	}
	if err := checkStiffness(e, i); err != nil {
		return nil, err
	}
	ends, err := ContinuousSpanEnds(spans)
	if err != nil {
		return nil, err
	}
	out := make([]Extremes[T], len(spans))
	for q, s := range spans {
		b, err := newSpanBeam(s, ends[q])
		if err != nil {
			return nil, err
		}
		out[q], err = SearchExtremes[T](b, e, i, nil)
		if err != nil {
			return nil, err
		}
	}
	return out, nil
}
