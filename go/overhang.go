package beams

// OverhangPoint integrates EI*y"=M for a tip force p beyond the right support. Lengths share units; p is force. Constructor checks inputs.
type OverhangPoint[T Float] struct{ span, overhang, p T }

// NewOverhangPoint places p at span+overhang. Units: length, length, force. *InvalidInputError checks positive finite span, overhang, then finite p.
func NewOverhangPoint[T Float](span, overhang, p T) (OverhangPoint[T], error) {
	return checkedBeam(OverhangPoint[T]{span, overhang, p}, checkPositive("span", span), checkPositive("overhang", overhang), checkFinite("p", p))
}

// Length returns span+overhang in length units; no errors.
func (b OverhangPoint[T]) Length() T { return b.span + b.overhang }

// Reactions returns Fa=-p*overhang/span and Fb=p*(span+overhang)/span in force units. Errors: *NoValueError for nonfinite results.
func (b OverhangPoint[T]) Reactions() (Reactions[T], error) {
	return Reactions[T]{ForceA: -(b.p * (b.overhang / b.span)), ForceB: b.p * ((b.span + b.overhang) / b.span)}.checked()
}

// At integrates EI*y"=M piecewise at the right support. Units: force, moment, radians, length; e force/length², i length⁴. Errors: *InvalidInputError for x,e,i in order, or *NoValueError.
func (b OverhangPoint[T]) At(x, e, i T) (Response[T], error) {
	if err := checkAt(x, b.Length(), e, i); err != nil {
		return Response[T]{}, err
	}
	l := b.span
	g := b.overhang / l
	var v, m, t, d T
	if x < l {
		xi, xr := x/l, (l-x)/l
		v, m = -g, -g*xi
		t = g * (1 - T(3*xi*xi)) / 6
		d = g * xi * xr * (1 + xi) / 6
	} else {
		sg, rho := (x-l)/l, (b.overhang-(x-l))/l
		v = 1
		if x >= l+b.overhang {
			v = 0
		}
		m = -rho
		t = -g/3 - T(sg*(g+rho)/2)
		d = -sg * (T(2*g) + T(sg*(T(2*g)+rho))) / 6
	}
	return factorsFromForce(b.p, l, e, i).response(v, m, t, d)
}

// Extremes compares tip deflection with stationary deflection at span/sqrt(3); moment is -p*overhang at span. Units: moment and length. Errors: *InvalidInputError for e,i or *NoValueError.
func (b OverhangPoint[T]) Extremes(e, i T) (Extremes[T], error) {
	if err := checkStiffness(e, i); err != nil {
		return Extremes[T]{}, err
	}
	l := b.span
	g := b.overhang / l
	f := factorsFromForce(b.p, l, e, i)
	r3 := sqrt(T(3))
	tip, mid := g*g*(1+g)/3, g/(9*r3)
	d := Extreme[T]{f.deflection * mid, l / r3}
	if tip > mid {
		d = Extreme[T]{f.deflection * -tip, l + b.overhang}
	}
	return Extremes[T]{Extreme[T]{f.moment * -g, l}, d}.checked()
}

// OverhangUniform integrates EI*y"=M for full uniform load w on span plus right overhang. w is force/length; constructor checks inputs.
type OverhangUniform[T Float] struct{ span, overhang, w T }

// NewOverhangUniform applies w to span+overhang. Units: length, length, force/length. *InvalidInputError checks positive finite span, overhang, then finite w.
func NewOverhangUniform[T Float](span, overhang, w T) (OverhangUniform[T], error) {
	return checkedBeam(OverhangUniform[T]{span, overhang, w}, checkPositive("span", span), checkPositive("overhang", overhang), checkFinite("w", w))
}

// Length returns span+overhang in length units; no errors.
func (b OverhangUniform[T]) Length() T { return b.span + b.overhang }

// Reactions returns w*span*(1-g²)/2 and w*span*(1+g)²/2, g=overhang/span, in force units. Errors: *NoValueError for nonfinite results.
func (b OverhangUniform[T]) Reactions() (Reactions[T], error) {
	f, g := b.w*b.span, b.overhang/b.span
	return Reactions[T]{ForceA: f * ((1 - g) * (1 + g) / 2), ForceB: f * ((1 + g) * (1 + g) / 2)}.checked()
}

// At integrates EI*y"=M with zero deflection at both supports. Units: force, moment, radians, length; e force/length², i length⁴. Errors: *InvalidInputError for x,e,i in order, or *NoValueError.
func (b OverhangUniform[T]) At(x, e, i T) (Response[T], error) {
	if err := checkAt(x, b.Length(), e, i); err != nil {
		return Response[T]{}, err
	}
	l := b.span
	g := b.overhang / l
	g2 := g * g
	var v, m, t, d T
	if x < l {
		xi, xr := x/l, (l-x)/l
		v = (1-g)*(1+g)/2 - xi
		m = xi * (xr - g2) / 2
		t = -(T((1-T(2*g2))-T(6*(1-g2)*xi*xi)) + T(4*xi*xi*xi)) / 24
		d = -xi * xr * ((1 + T(xi*xr)) - T(2*g2*(1+xi))) / 24
	} else {
		sg, rho := (x-l)/l, (b.overhang-(x-l))/l
		v, m = rho, -rho*rho/2
		t = (1-T(4*g2))/24 - T(sg*T(T(g2+T(g*rho))+T(rho*rho))/6)
		d = sg * ((1 - T(4*g2)) - T(sg*(T(T(3*g2)+T(2*g*rho))+T(rho*rho)))) / 24
	}
	return factorsFromForce(b.w*l, l, e, i).response(v, m, t, d)
}

// OverhangBothUniform integrates EI*y"=M for uniform load w and two free overhangs. w is force/length; constructor checks inputs.
type OverhangBothUniform[T Float] struct{ left, span, right, w T }

// NewOverhangBothUniform sets supports at left and left+span. Units: lengths and force/length. *InvalidInputError checks left>=0, span>0, right>=0, then finite w; all inputs must be finite.
func NewOverhangBothUniform[T Float](left, span, right, w T) (OverhangBothUniform[T], error) {
	return checkedBeam(OverhangBothUniform[T]{left, span, right, w}, checkNonNegative("left", left), checkPositive("span", span), checkNonNegative("right", right), checkFinite("w", w))
}

// Length returns left+span+right in length units; no errors.
func (b OverhangBothUniform[T]) Length() T { return b.left + b.span + b.right }

// Reactions returns Fa=w*Length*(span+left-right)/(2*span), Fb=w*Length-Fa, in force units. Errors: *NoValueError for nonfinite results.
func (b OverhangBothUniform[T]) Reactions() (Reactions[T], error) {
	total := b.w * b.Length()
	a := total * ((b.span + (b.left - b.right)) / b.span / 2)
	return Reactions[T]{ForceA: a, ForceB: total - a}.checked()
}

// At integrates EI*y"=M over the three regions, with right-side support shear. Units: force, moment, radians, length; e force/length², i length⁴. Errors: *InvalidInputError for x,e,i in order, or *NoValueError.
func (b OverhangBothUniform[T]) At(x, e, i T) (Response[T], error) {
	if err := checkAt(x, b.Length(), e, i); err != nil {
		return Response[T]{}, err
	}
	a, bb := b.left/b.span, b.right/b.span
	a2, b2 := a*a, bb*bb
	end := b.left + b.span
	var v, m, t, d T
	switch {
	case x < b.left:
		z, q := (b.left-x)/b.span, x/b.span
		ta := T(T(-1+T(4*a2))+T(2*b2)) / 24
		v, m = -q, -q*q/2
		t = ta + T(z*T(T(a2+T(a*q))+T(q*q))/6)
		d = T(-z*ta) - T(z*z*(T(T(3*a2)+T(2*a*q))+T(q*q))/24)
	case x < end || (b.right == 0 && x == b.Length()):
		u, r := (x-b.left)/b.span, (end-x)/b.span
		q := u * r
		v = (T(r-u) + T((a-bb)*(a+bb))) / 2
		m = T(T(q-T(a2*r))-T(b2*u)) / 2
		t = T(T(-(r-u)*(1+T(2*q)))+T(2*a2*(T(3*r*r)-1))) + T(2*b2*(1-T(3*u*u)))
		t /= 24
		d = -q * (T(T(1+q)-T(2*a2*(1+r))) - T(2*b2*(1+u))) / 24
	default:
		z, q := (x-end)/b.span, (b.right-(x-end))/b.span
		tb := T(T(1-T(2*a2))-T(4*b2)) / 24
		v, m = q, -q*q/2
		t = tb - T(z*T(T(b2+T(bb*q))+T(q*q))/6)
		d = T(z*tb) - T(z*z*(T(T(3*b2)+T(2*bb*q))+T(q*q))/24)
	}
	return factorsFromForce(b.w*b.span, b.span, e, i).response(v, m, t, d)
}

// OverhangBothPoint integrates EI*y"=M for force p at a with two free overhangs. Positions are lengths; p is force. Constructor checks inputs.
type OverhangBothPoint[T Float] struct{ left, span, right, a, p T }

// NewOverhangBothPoint sets supports at left and left+span and force p at a. Units: lengths and force. *InvalidInputError checks left>=0, span>0, right>=0, a in [0,Length], then finite p, all finite.
func NewOverhangBothPoint[T Float](left, span, right, a, p T) (OverhangBothPoint[T], error) {
	return checkedBeam(OverhangBothPoint[T]{left, span, right, a, p}, checkNonNegative("left", left), checkPositive("span", span), checkNonNegative("right", right), checkPosition("a", a, T(left+span)+right), checkFinite("p", p))
}

// Length returns left+span+right in length units; no errors.
func (b OverhangBothPoint[T]) Length() T { return b.left + b.span + b.right }

func (b OverhangBothPoint[T]) ratios() (T, T) {
	end := b.left + b.span
	if b.a > end {
		distance := b.a - end
		if b.a == b.Length() {
			distance = b.right
		}
		g := distance / b.span
		return 1 + g, -g
	}
	if b.a < b.left {
		g := (b.left - b.a) / b.span
		return -g, 1 + g
	}
	return (b.a - b.left) / b.span, (end - b.a) / b.span
}

// Reactions returns Fa=p*beta, Fb=p*alpha, alpha=(a-left)/span, beta=1-alpha, in force units. Errors: *NoValueError for nonfinite results.
func (b OverhangBothPoint[T]) Reactions() (Reactions[T], error) {
	alpha, beta := b.ratios()
	return Reactions[T]{ForceA: b.p * beta, ForceB: b.p * alpha}.checked()
}

// At reflects a left-overhang force, integrates EI*y"=M, and extends unloaded ends linearly. Units: force, moment, radians, length; e force/length², i length⁴. Errors: *InvalidInputError for x,e,i in order, or *NoValueError.
func (b OverhangBothPoint[T]) At(x, e, i T) (Response[T], error) {
	if err := checkAt(x, b.Length(), e, i); err != nil {
		return Response[T]{}, err
	}
	z, u, c, flip, outside := b.project(x)
	y, err := b.projectedResponse(u, c, e, i, outside)
	if err != nil {
		return Response[T]{}, err
	}
	if (flip && x <= b.a) || (b.a > b.left+b.span && x >= b.a) {
		y.Moment = 0
	}
	if z != u {
		y.Deflection = y.Deflection + T((z-u)*y.Slope)
	}
	if flip {
		y.Slope = -y.Slope
	}
	y.Shear = b.p * b.shearRatio(x)
	return y.checked()
}

func (b OverhangBothPoint[T]) project(x T) (z, u, c T, flip, outside bool) {
	end := b.left + b.span
	flip = b.a < b.left
	z = x - b.left
	switch {
	case (!flip && x == b.left) || (flip && x == end):
		z = 0
	case (!flip && x == end) || (flip && x == b.left):
		z = b.span
	case flip:
		z = end - x
	}
	outside = b.a < b.left || b.a > end
	c = b.a - end
	if flip {
		c = b.left - b.a
	} else if b.a == b.Length() {
		c = b.right
	}
	limit := b.span
	if outside {
		limit = b.span + c
	}
	u = min(max(z, T(0)), limit)
	return z, u, c, flip, outside
}

func (b OverhangBothPoint[T]) projectedResponse(u, c, e, i T, outside bool) (Response[T], error) {
	end := b.left + b.span
	var y Response[T]
	var err error
	if outside {
		var pt OverhangPoint[T]
		pt, err = NewOverhangPoint(b.span, c, b.p)
		if err == nil {
			y, err = pt.At(u, e, i)
		}
	} else {
		a := b.a - b.left
		if b.a == end {
			a = b.span
		}
		var pt SimplePoint[T]
		pt, err = NewSimplePoint(b.span, a, b.p)
		if err == nil {
			y, err = pt.At(u, e, i)
		}
	}
	if err != nil {
		return Response[T]{}, err
	}
	return y, err
}

func (b OverhangBothPoint[T]) shearRatio(x T) T {
	end := b.left + b.span
	alpha, beta := b.ratios()
	var v T
	switch {
	case x == b.Length() && end == b.Length():
		v = -alpha
	case x < b.left:
		if x >= b.a {
			v = -1
		}
	case x < end:
		if x < b.a {
			v = beta
		} else {
			v = -alpha
		}
	case x < b.a:
		v = 1
	}
	return v
}
