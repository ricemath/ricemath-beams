package beams

// LoadedBeam integrates singularity terms for EI*y"=M on one span. Lengths and loads use consistent units. Constructors validate inputs; Reactions and At report nonfinite results.
type LoadedBeam[T Float] struct {
	length   T
	supports Supports
	loads    []Load[T]
}

// LoadedBeamSimple constructs a simple span using singularity functions. Units: length, force, force/length and force*length. InvalidInputError checks length then loads in order.
func LoadedBeamSimple[T Float](length T, loads []Load[T]) (LoadedBeam[T], error) {
	return NewLoadedBeam(length, SupportsSimpleSimple, loads)
}

// NewLoadedBeam constructs a span for the named supports using EI*y"=M. Units: length, force, force/length and force*length. InvalidInputError checks length, supports, then loads. Loads are copied so later caller changes cannot invalidate the beam.
func NewLoadedBeam[T Float](length T, supports Supports, loads []Load[T]) (LoadedBeam[T], error) {
	if err := checkPositive("length", length); err != nil {
		return LoadedBeam[T]{}, err
	}
	if supports < SupportsSimpleSimple || supports > SupportsFixedSimple {
		return LoadedBeam[T]{}, invalid("supports", "unknown support pair")
	}
	for _, load := range loads {
		if err := checkLoad(length, load); err != nil {
			return LoadedBeam[T]{}, err
		}
	}
	return LoadedBeam[T]{length, supports, append([]Load[T](nil), loads...)}, nil
}

func checkLoad[T Float](length T, l Load[T]) error {
	switch l.Kind {
	case LoadPoint:
		_, err := checkedBeam(l, checkPosition("loads", l.A, length), checkFinite("loads", l.P))
		return err
	case LoadCouple:
		_, err := checkedBeam(l, checkPosition("loads", l.A, length), checkFinite("loads", l.M))
		return err
	case LoadDistributed:
		_, err := checkedBeam(l, checkPosition("loads", l.A1, length), checkPosition("loads", l.A2, length), checkFinite("loads", l.W1), checkFinite("loads", l.W2))
		if err != nil {
			return err
		}
		if l.A2 <= l.A1 {
			return invalid("loads", "a2 must be greater than a1")
		}
		return nil
	default:
		return invalid("loads", "unknown load kind")
	}
}

func loadTerms[T Float](l Load[T], x T) [4]T {
	switch l.Kind {
	case LoadPoint:
		if x < l.A {
			return [4]T{}
		}
		u := x - l.A
		return [4]T{l.P * bracket(x, l.A, 0), l.P * u, l.P * u * u / 2, l.P * u * u * u / 6}
	case LoadCouple:
		if x < l.A {
			return [4]T{}
		}
		u := x - l.A
		return [4]T{0, -l.M * bracket(x, l.A, 0), -l.M * u, -l.M * u * u / 2}
	case LoadDistributed:
		return distributedTerms(l, x)
	default:
		return [4]T{}
	}
}

func distributedTerms[T Float](l Load[T], x T) [4]T {
	if x < l.A1 {
		return [4]T{}
	}
	c := l.A2 - l.A1
	k := (l.W2 - l.W1) / c
	u := c
	if x <= l.A2 {
		u = x - l.A1
	}
	v := T(l.W1*u) + T(k*u*u/2)
	m := T(l.W1*u*u/2) + T(k*u*u*u/6)
	t := T(l.W1*u*u*u/6) + T(k*u*u*u*u/24)
	d := T(l.W1*u*u*u*u/24) + T(k*u*u*u*u*u/120)
	if x <= l.A2 {
		return [4]T{v, m, t, d}
	}
	s := x - l.A2
	return [4]T{v, m + T(v*s), T(t+T(m*s)) + T(v*s*s/2), T(T(d+T(t*s))+T(m*s*s/2)) + T(v*s*s*s/6)}
}

func (b LoadedBeam[T]) sums(x T) [4]T {
	var out [4]T
	for _, load := range b.loads {
		for q, term := range loadTerms(load, x) {
			out[q] += term
		}
	}
	return out
}

func (b LoadedBeam[T]) start() (T, T, T) {
	s := b.sums(b.length)
	lv, lm, lt, ld, l := s[0], s[1], s[2], s[3], b.length
	switch b.supports {
	case SupportsSimpleSimple:
		ra := lm / l
		return ra, 0, (ld + T(-1*ra*l*l*l/6)) / l
	case SupportsFixedFree:
		return lv, lm - T(lv*l), 0
	case SupportsFixedFixed:
		ra := (T(6*lt*l) - T(12*ld)) / (l * l * l)
		return ra, lt/l - T(ra*l/2), 0
	case SupportsFixedSimple:
		ra := 3 * (lm*l*l/2 - ld) / (l * l * l)
		return ra, lm - T(ra*l), 0
	}
	return 0, 0, 0
}

// Length returns L in length units; no errors.
func (b LoadedBeam[T]) Length() T { return b.length }

// Reactions balances integrated loads: Fb=total-Fa, with sagging end moments. Units: force and force*length. NoValueError reports overflow.
func (b LoadedBeam[T]) Reactions() (Reactions[T], error) {
	ra, ma, _ := b.start()
	s := b.sums(b.length)
	var mb T
	if b.supports == SupportsFixedFixed {
		mb = ma + T(ra*b.length) - s[1]
	}
	return Reactions[T]{ra, s[0] - ra, ma, mb}.checked()
}

// At subtracts integrated load terms from the support solution of EI*y"=M. Units: force, moment, radians, length; e force/length², i length⁴. InvalidInputError checks x,e,i; NoValueError reports overflow. Loads at x count on the right.
func (b LoadedBeam[T]) At(x, e, i T) (Response[T], error) {
	if err := checkAt(x, b.length, e, i); err != nil {
		return Response[T]{}, err
	}
	ra, ma, t0 := b.start()
	s := b.sums(x)
	return Response[T]{ra - s[0], ma + T(ra*x) - s[1], (T(t0+T(ma*x)) + T(ra*x*x/2) - s[2]) / e / i, (T(T(t0*x)+T(ma*x*x/2)) + T(ra*x*x*x/6) - s[3]) / e / i}.checked()
}
