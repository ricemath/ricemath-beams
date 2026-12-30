package beams

import "math"

func propagateInfluence[T Float](kind string, nominal T, values, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	c, err := newUncertaintyContext(values, stdDev, correlation)
	if err != nil {
		return Uncertain[T]{}, err
	}
	l := c.jets[0]
	c.positive("span", l)
	if len(values) == 2 {
		c.position("load_x", c.jets[1], l)
		return finishUncertain(c, nominal, influenceJet(kind, c.jets, true))
	}
	x, a := c.jets[1], c.jets[2]
	c.position("section", x, l)
	c.position("load_x", a, l)
	if len(values) == 5 {
		c.positive("e", c.jets[3])
		c.positive("i", c.jets[4])
	}
	left := a.v <= x.v
	j := influenceJet(kind, c.jets, left)
	if (kind == "Shear" || kind == "Moment") && c.near(a.sub(x)) {
		alternate := influenceJet(kind, c.jets, !left)
		seam := append([]jet(nil), c.jets...)
		seam[2].v = x.v
		step := math.Abs(influenceJet(kind, seam, true).v - influenceJet(kind, seam, false).v)
		r, seamErr := seamUncertain(c, nominal, j, alternate, step, "load_x - section")
		if seamErr != nil {
			return Uncertain[T]{}, seamErr
		}
		if r.Err != nil {
			return Uncertain[T]{}, &JumpError{Input: "load_x - section"}
		}
		return r, nil
	}
	return finishUncertain(c, nominal, j)
}

type beamJets func(string, []jet, bool) [4]jet

func nominalBeam[T Float](operation string, n int, values []T, factory func([]T) (Beam[T], error)) ([4]T, error) {
	b, err := factory(values)
	if err != nil {
		return [4]T{}, err
	}
	switch operation {
	case "reactions":
		r, e := b.Reactions()
		return [4]T{r.ForceA, r.ForceB, r.MomentA, r.MomentB}, e
	case "at":
		r, e := b.At(values[n], values[n+1], values[n+2])
		return [4]T{r.Shear, r.Moment, r.Slope, r.Deflection}, e
	default:
		ext, ok := b.(ClosedFormExtremes[T])
		if !ok {
			return [4]T{}, &NoValueError{Reason: "no closed-form extrema"}
		}
		r, e := ext.Extremes(values[n], values[n+1])
		return [4]T{r.Moment.Value, r.Moment.X, r.Deflection.Value, r.Deflection.X}, e
	}
}

func beamLimits(c *uncertaintyContext, kind, operation string, n int) {
	l := c.jets[0]
	name := "span"
	if len(kind) >= 10 && kind[:10] == "Cantilever" {
		name = "length"
	}
	c.positive(name, l)
	if kind == "SimplePoint" || kind == "CantileverPoint" {
		c.position("a", c.jets[1], l)
	}
	if operation == "at" {
		c.position("x", c.jets[n], l)
	}
	if operation != "reactions" {
		c.positive("e", c.jets[len(c.jets)-2])
		c.positive("i", c.jets[len(c.jets)-1])
	}
}

func propagateBeam[T Float](kind, operation string, count, n int, values, stdDev []T, correlation [][]T, factory func([]T) (Beam[T], error), formula beamJets) ([4]Uncertain[T], error) {
	var result [4]Uncertain[T]
	if err := checkLen("values", values, count); err != nil {
		return result, err
	}
	plain, err := nominalBeam(operation, n, values, factory)
	if err != nil {
		return result, err
	}
	c, err := newUncertaintyContext(values, stdDev, correlation)
	if err != nil {
		return result, err
	}
	beamLimits(c, kind, operation, n)
	left := true
	if n == 3 && kind != "SimpleEndMoments" {
		switch operation {
		case "at":
			left = c.jets[n].v < c.jets[1].v
		case "extremes":
			left = c.jets[1].v >= c.jets[0].v/2
		}
	}
	jets := formula(operation, c.jets, left)
	for k := range result {
		result[k], err = finishUncertain(c, plain[k], jets[k])
		if err != nil {
			return result, err
		}
	}
	return beamSeams(c, kind, operation, plain, &jets, result, formula)
}

func beamSeams[T Float](c *uncertaintyContext, kind, operation string, plain [4]T, jets *[4]jet, result [4]Uncertain[T], formula beamJets) ([4]Uncertain[T], error) {
	var err error
	left := true
	if operation == "at" {
		left = c.jets[3].v < c.jets[1].v
	}
	if (kind == "SimplePoint" || kind == "CantileverPoint") && operation == "at" && c.near(c.jets[3].sub(c.jets[1])) {
		alternate := formula(operation, c.jets, !left)
		seam := append([]jet(nil), c.jets...)
		seam[3].v = seam[1].v
		before, after := formula(operation, seam, true), formula(operation, seam, false)
		for k := range 2 {
			result[k], err = seamUncertain(c, plain[k], jets[k], alternate[k], math.Abs(before[k].v-after[k].v), "x - a")
			if err != nil {
				return result, err
			}
		}
	}
	if kind == "SimplePoint" && operation == "extremes" && c.near(c.jets[0].sub(jc(2).mul(c.jets[1]))) {
		before, after := formula(operation, c.jets, true), formula(operation, c.jets, false)
		seam := append([]jet(nil), c.jets...)
		seam[1].v = seam[0].v / 2
		sb, sa := formula(operation, seam, true), formula(operation, seam, false)
		for k := 2; k < 4; k++ {
			result[k], err = seamUncertain(c, plain[k], before[k], after[k], math.Abs(sb[k].v-sa[k].v), "span - 2 a")
			if err != nil {
				return result, err
			}
		}
	}
	return result, c.err
}
