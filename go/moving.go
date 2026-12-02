package beams

func checkTrain[T Float](axles, spacings []T) error {
	if len(axles) == 0 {
		return invalid("axles", "must contain at least one axle")
	}
	for _, p := range axles {
		if err := checkNonNegative("axles", p); err != nil {
			return err
		}
	}
	if err := checkLen("spacings", spacings, len(axles)-1); err != nil {
		return err
	}
	for _, s := range spacings {
		if err := checkPositive("spacings", s); err != nil {
			return err
		}
	}
	return nil
}

func unitMoment[T Float](span, section, loadX T) T {
	if loadX <= section {
		return loadX * ((span - section) / span)
	}
	return section * ((span - loadX) / span)
}

func axleOffset[T Float](spacings []T, k int) T {
	var sum T
	for _, s := range spacings[:k] {
		sum += s
	}
	return sum
}

func keepMovingBest[T Float](best *MovingMoment[T], found *bool, c MovingMoment[T]) {
	if !*found || c.Value > best.Value || (c.Value == best.Value && c.Front < best.Front) {
		*best = c
		*found = true
	}
}

func checkedMoving[T Float](m MovingMoment[T]) (MovingMoment[T], error) {
	if !isFinite(m.Value) || !isFinite(m.Section) || !isFinite(m.Front) {
		return MovingMoment[T]{}, noValue()
	}
	return m, nil
}

// MovingMaxMomentAt maximizes sum(p*InfluenceMoment(span,section,front-offset))
// over fronts putting each axle at section. Ties retain the smaller front.
// Value is force*length; Section and Front are lengths. Axles outside the span
// carry no load. Errors are InvalidInput for span, section, axles or spacings,
// LengthMismatch for spacing count, or NoValue; checks follow argument order.
func MovingMaxMomentAt[T Float](span, section T, axles, spacings []T) (MovingMoment[T], error) {
	if err := checkPositive("span", span); err != nil {
		return MovingMoment[T]{}, err
	}
	if err := checkPosition("section", section, span); err != nil {
		return MovingMoment[T]{}, err
	}
	if err := checkTrain(axles, spacings); err != nil {
		return MovingMoment[T]{}, err
	}
	var best MovingMoment[T]
	found := false
	for k := range axles {
		front := section + axleOffset(spacings, k)
		var moment T
		for q, p := range axles {
			x := front - axleOffset(spacings, q)
			if x >= 0 && x <= span {
				moment = T(p*unitMoment(span, section, x)) + moment
			}
		}
		keepMovingBest(&best, &found, MovingMoment[T]{moment, section, front})
	}
	return checkedMoving(best)
}

// MovingMaxMoment maximizes sum(p*InfluenceMoment) on the whole span. For each
// consecutive group it centers each axle and the resultant about midspan:
// front=(span+offset+cg)/2, clamped to the group's feasible fronts.
// Value is force*length; Section and Front are lengths. Ties retain the smaller
// front; a zero train gives zero fields. Errors are InvalidInput for span, axles
// or spacings, LengthMismatch for spacing count, or NoValue, in argument order.
func MovingMaxMoment[T Float](span T, axles, spacings []T) (MovingMoment[T], error) {
	if err := checkPositive("span", span); err != nil {
		return MovingMoment[T]{}, err
	}
	if err := checkTrain(axles, spacings); err != nil {
		return MovingMoment[T]{}, err
	}
	var best MovingMoment[T]
	found := false
	for i := range axles {
		for j := i; j < len(axles); j++ {
			lo := axleOffset(spacings, j)
			if i > 0 {
				lo = max(lo, span+axleOffset(spacings, i-1))
			}
			hi := span + axleOffset(spacings, i)
			if j < len(axles)-1 {
				hi = min(hi, axleOffset(spacings, j+1))
			}
			if lo > hi {
				continue
			}
			var w, wo T
			for q := i; q <= j; q++ {
				w += axles[q]
				wo = T(axles[q]*axleOffset(spacings, q)) + wo
			}
			if w <= 0 {
				continue
			}
			cg := wo / w
			for k := i; k <= j; k++ {
				front := (span + axleOffset(spacings, k) + cg) / 2
				front = max(lo, min(hi, front))
				section := front - axleOffset(spacings, k)
				var moment T
				for q := i; q <= j; q++ {
					moment = T(axles[q]*unitMoment(span, section, front-axleOffset(spacings, q))) + moment
				}
				keepMovingBest(&best, &found, MovingMoment[T]{moment, section, front})
			}
		}
	}
	return checkedMoving(best)
}
