package beams

// SearchExtremes maximizes |M| and |y| over 64 panels, 200-step shear/slope bisections and both sides of each couple. Ties keep smaller x; signs are preserved. Two roots in one panel can be missed. Units: e force/length², i length⁴, couples length; results moment and length. Errors: *InvalidInputError for e,i,couples in order, errors from Beam.At, or *NoValueError for nonfinite results.
func SearchExtremes[T Float](beam Beam[T], e, i T, couples []T) (Extremes[T], error) {
	if err := checkStiffness(e, i); err != nil {
		return Extremes[T]{}, err
	}
	length := beam.Length()
	for _, c := range couples {
		if err := checkPosition("couples", c, length); err != nil {
			return Extremes[T]{}, err
		}
	}
	left, err := beam.At(0, e, i)
	if err != nil {
		return Extremes[T]{}, err
	}
	best := Extremes[T]{Extreme[T]{left.Moment, 0}, Extreme[T]{left.Deflection, 0}}
	lx := T(0)
	for j := 1; j <= 64; j++ {
		rx := length * (T(j) / 64)
		if j == 64 {
			rx = length
		}
		right, err := beam.At(rx, e, i)
		if err != nil {
			return Extremes[T]{}, err
		}
		consider(&best, right, rx)
		for _, slope := range []bool{false, true} {
			if err := bisectExtreme(beam, e, i, &best, searchSide[T]{lx, left}, searchSide[T]{rx, right}, slope); err != nil {
				return Extremes[T]{}, err
			}
		}
		lx, left = rx, right
	}
	for _, c := range couples {
		at, err := beam.At(c, e, i)
		if err != nil {
			return Extremes[T]{}, err
		}
		consider(&best, at, c)
		if c > 0 {
			lo := c * (1 - epsilon[T]())
			at, err := beam.At(lo, e, i)
			if err != nil {
				return Extremes[T]{}, err
			}
			consider(&best, at, lo)
		}
	}
	return best.checked()
}

type searchSide[T Float] struct {
	x        T
	response Response[T]
}

func offer[T Float](best *Extreme[T], v, x T) {
	if abs(v) > abs(best.Value) || (abs(v) == abs(best.Value) && x < best.X) {
		*best = Extreme[T]{v, x}
	}
}

func consider[T Float](best *Extremes[T], r Response[T], x T) {
	offer(&best.Moment, r.Moment, x)
	offer(&best.Deflection, r.Deflection, x)
}

func searchComponent[T Float](r Response[T], slope bool) T {
	if slope {
		return r.Slope
	}
	return r.Shear
}

func strictSign[T Float](v, reference T) bool {
	if reference > 0 {
		return v > 0
	}
	return v < 0
}

func bisectExtreme[T Float](beam Beam[T], e, i T, best *Extremes[T], left, right searchSide[T], slope bool) error {
	fa, fb := searchComponent(left.response, slope), searchComponent(right.response, slope)
	keepLeft, reference := true, fa
	switch {
	case fa != 0 && !strictSign(fb, fa):
		keepLeft = true
	case fa == 0 && fb != 0:
		keepLeft, reference = false, fb
	default:
		return nil
	}
	for step := 0; step < 200; step++ {
		mid := left.x + (right.x-left.x)/2
		inside := mid > left.x && mid < right.x
		if !inside {
			break
		}
		response, err := beam.At(mid, e, i)
		if err != nil {
			return err
		}
		if strictSign(searchComponent(response, slope), reference) == keepLeft {
			left = searchSide[T]{mid, response}
		} else {
			right = searchSide[T]{mid, response}
		}
	}
	consider(best, left.response, left.x)
	consider(best, right.response, right.x)
	return nil
}
