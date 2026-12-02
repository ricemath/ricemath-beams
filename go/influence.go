package beams

// InfluenceReactionA returns (span-loadX)/span, upward reaction per unit downward force.
// Lengths use consistent units; the result is dimensionless. Errors are InvalidInput
// for span or load_x, in that order, or NoValue for a nonfinite result.
func InfluenceReactionA[T Float](span, loadX T) (T, error) {
	if err := checkPositive("span", span); err != nil {
		return 0, err
	}
	if err := checkPosition("load_x", loadX, span); err != nil {
		return 0, err
	}
	return value((span - loadX) / span)
}

// InfluenceReactionB returns loadX/span, upward reaction per unit downward force.
// Lengths use consistent units; the result is dimensionless. Errors are InvalidInput
// for span or load_x, in that order, or NoValue for a nonfinite result.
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
// The result is dimensionless shear per force; a force at the section counts.
// Errors are InvalidInput for span, section, load_x in order, or NoValue.
func InfluenceShear[T Float](span, section, loadX T) (T, error) {
	if err := checkInfluence(span, section, loadX); err != nil {
		return 0, err
	}
	if loadX <= section {
		return value(-(loadX / span))
	}
	return value((span - loadX) / span)
}

// InfluenceMoment returns loadX*((span-section)/span) if loadX<=section,
// else section*((span-loadX)/span). The result has length units (sagging moment
// per force). Errors are InvalidInput for span, section, load_x in order, or NoValue.
func InfluenceMoment[T Float](span, section, loadX T) (T, error) {
	if err := checkInfluence(span, section, loadX); err != nil {
		return 0, err
	}
	return value(unitMoment(span, section, loadX))
}

// InfluenceDeflection returns ((span/e)*(span/i)*span) times
// -alpha*xi*(distance*(beta+xi)+2*alpha*beta)/6, using the nearer-end ratios.
// It is upward displacement per unit force, in length/force units.
// Errors are InvalidInput for span, section, load_x, e, i in order, or NoValue.
func InfluenceDeflection[T Float](span, section, loadX, e, i T) (T, error) {
	a, b, x, d, err := influenceRatios(span, section, loadX, e, i)
	if err != nil {
		return 0, err
	}
	shape := -a * x * (T(d*(b+x)) + T(2*a*b)) / 6
	return value(((span / e) * (span / i) * span) * shape)
}

// InfluenceSlope returns ((span/e)*(span/i)) times sign*alpha*
// (beta*(1+alpha)-3*xi*xi)/6 with sign negative before loadX, positive otherwise.
// It is counterclockwise rotation per force (radians/force).
// Errors are InvalidInput for span, section, load_x, e, i in order, or NoValue.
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
