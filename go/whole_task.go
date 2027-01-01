package beams

import "errors"

// BeamCheckResult joins reactions, extremes, absolute stress and the span ratio.
// HasSpanRatio is false when the deflection is zero.
type BeamCheckResult[T Float] struct {
	Reactions         Reactions[T]
	LargestShear      T
	Extremes          Extremes[T]
	Stress, SpanRatio T
	HasSpanRatio      bool
}

// BeamCheck checks one beam. CaseKind 0..7 selects simple point, simple uniform,
// cantilever point, cantilever uniform, fixed point, fixed uniform, propped point,
// or propped uniform. A is the point position; Load is the force or uniform load.
// E, I and ExtremeFibre must be positive. Inputs use one consistent unit system.
// Invalid inputs and nonfinite results return the usual package errors.
func BeamCheck[T Float](length T, caseKind int, a, load, e, i, extremeFibre T) (BeamCheckResult[T], error) {
	var out BeamCheckResult[T]
	beam, err := checkBeam(length, caseKind, a, load)
	if err != nil {
		return out, err
	}
	if err = checkStiffness(e, i); err != nil {
		return out, err
	}
	if err = checkPositive("extreme_fibre", extremeFibre); err != nil {
		return out, err
	}
	total := load
	if caseKind%2 == 1 {
		total = T(load * length)
	}
	if !isFinite(total) {
		return out, noValue()
	}
	out.Reactions, err = beam.Reactions()
	if err != nil {
		return out, err
	}
	if closed, ok := beam.(interface {
		Extremes(T, T) (Extremes[T], error)
	}); ok {
		out.Extremes, err = closed.Extremes(e, i)
	} else {
		out.Extremes, err = SearchExtremes(beam, e, i, nil)
	}
	if err != nil {
		return out, err
	}
	out.LargestShear = abs(out.Reactions.ForceA)
	if other := abs(T(out.Reactions.ForceA - total)); other > out.LargestShear {
		out.LargestShear = other
	}
	out.Stress = T(abs(out.Extremes.Moment.Value)*extremeFibre) / i
	deflection := abs(out.Extremes.Deflection.Value)
	if deflection > 0 {
		out.SpanRatio = length / deflection
		out.HasSpanRatio = true
	}
	if !isFinite(out.LargestShear) || !isFinite(out.Stress) || !isFinite(out.SpanRatio) {
		return BeamCheckResult[T]{}, noValue()
	}
	return out, nil
}

func checkBeam[T Float](length T, caseKind int, a, load T) (Beam[T], error) {
	var beam Beam[T]
	var err error
	switch caseKind {
	case 0:
		beam, err = NewSimplePoint(length, a, load)
	case 1:
		beam, err = NewSimpleUniform(length, load)
	case 2:
		beam, err = NewCantileverPoint(length, a, load)
	case 3:
		beam, err = NewCantileverUniform(length, load)
	case 4:
		beam, err = NewFixedPoint(length, a, load)
	case 5:
		beam, err = NewFixedUniform(length, load)
	case 6:
		beam, err = NewProppedPoint(length, a, load)
	case 7:
		beam, err = NewProppedUniform(length, load)
	default:
		return nil, invalid("case_kind", "must be between 0 and 7")
	}
	if err != nil {
		var bad *InvalidInputError
		if errors.As(err, &bad) && bad.Name == "span" {
			err = invalid("length", bad.Reason)
		}
		return nil, err
	}
	return beam, nil
}
