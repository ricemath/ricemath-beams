package beams

// Sign rules S1 to S7: x runs from the left end; a downward force or load, and a clockwise
// couple, are positive; a reaction force is positive upward; a sagging moment is positive;
// shear is dM/dx; deflection is positive upward and slope is its derivative.

// Response is the state at one x. Shear is V = dM/dx (right side at a point force), Moment
// is M (sagging positive; right side at a couple), Slope is dy/dx in radians, Deflection is
// upward positive. Units are force, force*length, radians and length. No errors.
type Response[T Float] struct{ Shear, Moment, Slope, Deflection T }

// Reactions holds the support reactions: forces upward positive (force unit), moments the
// beam moment at a fixed support (force*length, sagging positive); 0 where there is none.
// It is a result container and performs no checks.
type Reactions[T Float] struct{ ForceA, ForceB, MomentA, MomentB T }

// Extreme is the value with the largest absolute value (it keeps its sign) and its
// position X in length units; on a tie X is the smaller position. Value has the units
// of the quantity being maximized. This container returns no errors.
type Extreme[T Float] struct{ Value, X T }

// Extremes holds the largest bending moment and the largest deflection with positions.
// Their value units are force*length and length. This container returns no errors.
type Extremes[T Float] struct{ Moment, Deflection Extreme[T] }

// MovingMoment is the largest moment of an axle train: Value, its Section position and
// the Front axle position. Value has force*length units; positions have length units.
// This container returns no errors.
type MovingMoment[T Float] struct{ Value, Section, Front T }

// SpanLoad is one span: Length > 0, uniform load W, point force P at A from the left support.
// Length and A have length units, W force/length, and P force. This container does not validate inputs.
type SpanLoad[T Float] struct{ Length, W, P, A T }

// SpanEnds holds the end moments and end shears of one continuous-beam span.
// Moment units are force*length and shear units are force. This container returns no errors.
type SpanEnds[T Float] struct{ MomentLeft, MomentRight, ShearLeft, ShearRight T }

// Supports is the support pair of a span: left end first, right end second.
type Supports int

// The four support pairs.
const (
	SupportsSimpleSimple Supports = iota
	SupportsFixedFree
	SupportsFixedFixed
	SupportsFixedSimple
)

// String names the support pair as the Rust variant.
func (s Supports) String() string {
	switch s {
	case SupportsSimpleSimple:
		return "SimpleSimple"
	case SupportsFixedFree:
		return "FixedFree"
	case SupportsFixedFixed:
		return "FixedFixed"
	case SupportsFixedSimple:
		return "FixedSimple"
	}
	return "Supports(invalid)"
}

// LoadKind selects the variant of a Load.
type LoadKind int

// The load variants.
const (
	LoadPoint LoadKind = iota
	LoadCouple
	LoadDistributed
)

// Load is one load on a span. Point uses A and P (force, downward positive); Couple uses A
// and M (clockwise positive); Distributed uses A1 < A2 and the intensities W1 at A1 and W2
// at A2 (force per length, downward positive). The constructors do not check inputs.
type Load[T Float] struct {
	Kind                    LoadKind
	A, P, M, A1, A2, W1, W2 T
}

// NewPointLoad returns a point force p at position a.
// Units are length for a and force for p. Inputs are unchecked; no errors are returned.
func NewPointLoad[T Float](a, p T) Load[T] { return Load[T]{Kind: LoadPoint, A: a, P: p} }

// NewCoupleLoad returns a couple m at position a.
// Units are length for a and force*length for m. Inputs are unchecked; no errors are returned.
func NewCoupleLoad[T Float](a, m T) Load[T] { return Load[T]{Kind: LoadCouple, A: a, M: m} }

// NewDistributedLoad returns a straight-line load from a1 (w1) to a2 (w2).
// Intensity is w1+(w2-w1)*(x-a1)/(a2-a1), in force/length units; positions have length
// units. Inputs are unchecked; no errors are returned.
func NewDistributedLoad[T Float](a1, a2, w1, w2 T) Load[T] {
	return Load[T]{Kind: LoadDistributed, A1: a1, A2: a2, W1: w1, W2: w2}
}

// Beam is a loaded beam. Length is the total length (units of length). Reactions returns
// *NoValueError if a reaction is not finite. At gives the state at x for e and i, and
// returns *InvalidInputError named x (outside 0..Length), e or i (not finite or not above
// 0), or *NoValueError.
type Beam[T Float] interface {
	Length() T
	Reactions() (Reactions[T], error)
	At(x, e, i T) (Response[T], error)
}

// ClosedFormExtremes is a Beam with closed-form largest moment and deflection. Extremes
// returns *InvalidInputError named e or i, or *NoValueError.
type ClosedFormExtremes[T Float] interface {
	Beam[T]
	Extremes(e, i T) (Extremes[T], error)
}

func (r Response[T]) checked() (Response[T], error) {
	if isFinite(r.Shear) && isFinite(r.Moment) && isFinite(r.Slope) && isFinite(r.Deflection) {
		return r, nil
	}
	return Response[T]{}, noValue()
}

func (r Reactions[T]) checked() (Reactions[T], error) {
	if isFinite(r.ForceA) && isFinite(r.ForceB) && isFinite(r.MomentA) && isFinite(r.MomentB) {
		return r, nil
	}
	return Reactions[T]{}, noValue()
}

func (r Extremes[T]) checked() (Extremes[T], error) {
	if isFinite(r.Moment.Value) && isFinite(r.Moment.X) && isFinite(r.Deflection.Value) && isFinite(r.Deflection.X) {
		return r, nil
	}
	return Extremes[T]{}, noValue()
}

// factors is design point B5: the factor of each quantity, so no L^3, L^4 or E*I is formed.
type factors[T Float] struct{ force, moment, slope, deflection T }

func factorsFromForce[T Float](f, length, e, i T) factors[T] {
	moment := f * length
	slope := (moment / e) * (length / i)
	return factors[T]{f, moment, slope, slope * length}
}

func factorsFromMoment[T Float](m, length, e, i T) factors[T] {
	slope := (m / e) * (length / i)
	return factors[T]{m / length, m, slope, slope * length}
}

func (f factors[T]) response(v, m, t, d T) (Response[T], error) {
	return Response[T]{f.force * v, f.moment * m, f.slope * t, f.deflection * d}.checked()
}
