package beams

// InfluenceReactionA returns (span-loadX)/span, dimensionless upward force per force.
// Errors: InvalidInput for span then load_x; NoValue for nonfinite output.
func InfluenceReactionA[T Float](span, loadX T) (T, error) {
	if err := checkPositive("span", span); err != nil {
		return 0, err
	}
	if err := checkPosition("load_x", loadX, span); err != nil {
		return 0, err
	}
	return value((span - loadX) / span)
}

// InfluenceReactionB returns loadX/span, dimensionless upward force per force.
// Errors: InvalidInput for span then load_x; NoValue for nonfinite output.
func InfluenceReactionB[T Float](span, loadX T) (T, error) {
	if err := checkPositive("span", span); err != nil {
		return 0, err
	}
	if err := checkPosition("load_x", loadX, span); err != nil {
		return 0, err
	}
	return value(loadX / span)
}

func checkInfluence[T Float](span, section, loadX T) error {
	if err := checkPositive("span", span); err != nil {
		return err
	}
	if err := checkPosition("section", section, span); err != nil {
		return err
	}
	return checkPosition("load_x", loadX, span)
}

// InfluenceShear returns -loadX/span if loadX<=section, else (span-loadX)/span.
// Units: force/force; section forces count. Errors: InvalidInput for span, section, load_x in order; NoValue.
func InfluenceShear[T Float](span, section, loadX T) (T, error) {
	if err := checkInfluence(span, section, loadX); err != nil {
		return 0, err
	}
	if loadX <= section {
		return value(-(loadX / span))
	}
	return value((span - loadX) / span)
}

// InfluenceMoment returns loadX*((span-section)/span) if loadX<=section, else section*((span-loadX)/span).
// Units: length (sagging moment/force). Errors: InvalidInput for span, section, load_x in order; NoValue.
func InfluenceMoment[T Float](span, section, loadX T) (T, error) {
	if err := checkInfluence(span, section, loadX); err != nil {
		return 0, err
	}
	return value(unitMoment(span, section, loadX))
}

// InfluenceDeflection returns ((span/e)*(span/i)*span)*(-a*x*(d*(b+x)+2*a*b)/6), using nearer-end ratios.
// Units: upward length/force. Errors: InvalidInput for span, section, load_x, e, i in order; NoValue.
func InfluenceDeflection[T Float](span, section, loadX, e, i T) (T, error) {
	a, b, x, d, err := influenceRatios(span, section, loadX, e, i)
	if err != nil {
		return 0, err
	}
	shape := -a * x * (T(d*(b+x)) + T(2*a*b)) / 6
	return value(((span / e) * (span / i) * span) * shape)
}

// InfluenceSlope returns ((span/e)*(span/i))*(sign*a*(b*(1+a)-3*x*x)/6), using nearer-end ratios.
// Sign is negative before loadX, positive otherwise; units: counterclockwise radians/force.
// Errors: InvalidInput for span, section, load_x, e, i in order; NoValue.
func InfluenceSlope[T Float](span, section, loadX, e, i T) (T, error) {
	a, b, x, _, err := influenceRatios(span, section, loadX, e, i)
	if err != nil {
		return 0, err
	}
	shape := a * (T(b*(1+a)) - T(3*x*x)) / 6
	sign := T(1)
	if section < loadX {
		sign = -1
	}
	return value(((span / e) * (span / i)) * (sign * shape))
}

func influenceRatios[T Float](l, x, a, e, i T) (alpha, beta, xi, distance T, err error) {
	if err = checkInfluence(l, x, a); err != nil {
		return
	}
	if err = checkStiffness(e, i); err != nil {
		return
	}
	alpha, beta = a/l, (l-a)/l
	if x < a {
		return beta, alpha, x / l, (a - x) / l, nil
	}
	return alpha, beta, (l - x) / l, (x - a) / l, nil
}
