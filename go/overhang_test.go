package beams

import "testing"

func rowReplay[T Float](t *testing.T, name, path string, build func([]T) (Beam[T], error), counts [4][2]int) {
	t.Helper()
	for j, what := range []string{"new", "reactions", "at", "extremes"} {
		if counts[j][0] == 0 {
			continue
		}
		report := replayFile(t, path, name, what, func(c, a []T) ([]T, error) {
			b, err := build(c)
			if err != nil || what == "new" {
				return nil, err
			}
			switch what {
			case "reactions":
				r, err := b.Reactions()
				if err == nil {
					rowEquilibrium(t, name, c, r)
				}
				return []T{r.ForceA, r.ForceB, r.MomentA, r.MomentB}, err
			case "at":
				r, err := b.At(a[0], a[1], a[2])
				return []T{r.Shear, r.Moment, r.Slope, r.Deflection}, err
			default:
				r, err := b.(ClosedFormExtremes[T]).Extremes(a[0], a[1])
				return []T{r.Moment.Value, r.Moment.X, r.Deflection.Value, r.Deflection.X}, err
			}
		})
		if report.rows != counts[j][0] || report.errors != counts[j][1] {
			t.Fatalf("%s %s counts: %+v", name, what, report)
		}
	}
}

func overhangReplays[T Float](t *testing.T) {
	at := 222
	if is32[T]() {
		at = 219
	}
	path := "../tests/fixtures/" + fixtureFile[T]()
	rowReplay(t, "overhang_point", path, func(c []T) (Beam[T], error) { return NewOverhangPoint(c[0], c[1], c[2]) }, [4][2]int{{10, 10}, {16, 0}, {at, 9}, {18, 2}})
	rowReplay(t, "overhang_uniform", path, func(c []T) (Beam[T], error) { return NewOverhangUniform(c[0], c[1], c[2]) }, [4][2]int{{10, 10}, {16, 0}, {at, 9}, {}})
	suffix := ".tsv"
	if is32[T]() {
		suffix = "_f32.tsv"
	}
	rowReplay(t, "overhang_both_uniform", "../tests/data/overhang_both_uniform"+suffix, func(c []T) (Beam[T], error) { return NewOverhangBothUniform(c[0], c[1], c[2], c[3]) }, [4][2]int{{4, 4}, {8, 1}, {11, 4}, {}})
	rowReplay(t, "overhang_both_point", "../tests/data/overhang_both_point"+suffix, func(c []T) (Beam[T], error) { return NewOverhangBothPoint(c[0], c[1], c[2], c[3], c[4]) }, [4][2]int{{5, 5}, {9, 1}, {12, 4}, {}})
}

// Given generated fixtures, when all four overhang types run, then oracle values and errors match.
func TestOverhangPointOverhangUniformOverhangBothUniformOverhangBothPointReplay(t *testing.T) {
	overhangReplays[float64](t)
	overhangReplays[float32](t)
}

func rowAt[T Float](t *testing.T, b Beam[T], x, e, i T) [4]T {
	t.Helper()
	r, err := b.At(x, e, i)
	if err != nil {
		t.Fatal(err)
	}
	return [4]T{r.Shear, r.Moment, r.Slope, r.Deflection}
}

func rowReactions[T Float](t *testing.T, b Beam[T]) [4]T {
	t.Helper()
	r, err := b.Reactions()
	if err != nil {
		t.Fatal(err)
	}
	return [4]T{r.ForceA, r.ForceB, r.MomentA, r.MomentB}
}

func rowClose[T Float](t *testing.T, got, want, scale T, k T) {
	t.Helper()
	if !isFinite(got) || abs(got-want) > k*epsilon[T]()*scale {
		t.Fatalf("got %g want %g scale %g", got, want, scale)
	}
}

func rowDoubling[T Float](t *testing.T, a, b Beam[T], xs []T) {
	t.Helper()
	r, s := rowReactions(t, a), rowReactions(t, b)
	for j := range r {
		if s[j] != 2*r[j] {
			t.Fatalf("reaction %d: %g != 2*%g", j, s[j], r[j])
		}
	}
	for _, x := range xs {
		r, s := rowAt(t, a, x, 2, 2), rowAt(t, b, x, 2, 2)
		for j := range r {
			if s[j] != 2*r[j] {
				t.Fatalf("x=%g field %d: %g != 2*%g", x, j, s[j], r[j])
			}
		}
	}
}

// Given either overhang load, when doubled and sampled, then scaling and support/free-end boundaries hold.
func overhangProperties[T Float](t *testing.T) {
	p, err := NewOverhangPoint(T(6), T(2), T(3))
	if err != nil {
		t.Fatal(err)
	}
	p2, _ := NewOverhangPoint(T(6), T(2), T(6))
	u, _ := NewOverhangUniform(T(6), T(2), T(3))
	u2, _ := NewOverhangUniform(T(6), T(2), T(6))
	for _, pair := range [][2]Beam[T]{{p, p2}, {u, u2}} {
		b := pair[0]
		if b.Length() != 8 {
			t.Fatal("length", b.Length())
		}
		xs := []T{0, 1, 3, 5, 6, 7, 8}
		rowDoubling(t, b, pair[1], xs)
		var scale [4]T
		for _, x := range xs {
			for j, v := range rowAt(t, b, x, 2, 4) {
				scale[j] = max(scale[j], abs(v))
			}
		}
		for _, x := range []T{0, 6} {
			rowClose(t, rowAt(t, b, x, 2, 4)[3], 0, scale[3], 64)
		}
		tip := rowAt(t, b, T(8), T(2), T(4))
		rowClose(t, tip[0], 0, scale[0], 64)
		rowClose(t, tip[1], 0, scale[1], 64)
		rowClose(t, rowAt(t, p, T(0), T(2), T(4))[1], 0, scale[1], 64)
	}
}

func TestOverhangPointOverhangUniformProperties(t *testing.T) {
	overhangProperties[float64](t)
	overhangProperties[float32](t)
}

func rowMomentDerivative(t *testing.T, b Beam[float64], xs []float64, vmax float64) {
	t.Helper()
	h := b.Length() / 1024
	for _, x := range xs {
		lo, hi := rowAt(t, b, x-h, 2, 4), rowAt(t, b, x+h, 2, 4)
		mid := rowAt(t, b, x, 2, 4)
		if abs((hi[1]-lo[1])/(2*h)-mid[0]) > 1e-5*vmax {
			t.Fatalf("moment derivative at %g", x)
		}
	}
}

// Given positions away from supports and forces, when centrally differenced, then dM/dx=V.
func TestOverhangPointOverhangUniformMomentDerivative(t *testing.T) {
	p, _ := NewOverhangPoint(6.0, 2.0, 3.0)
	u, _ := NewOverhangUniform(6.0, 2.0, 3.0)
	xs := []float64{0.5, 2, 4, 6.5, 7.5}
	rowMomentDerivative(t, p, xs, 3)
	rowMomentDerivative(t, u, xs, 10)
}

// Given loads in each region, when mirrored, then responses and equilibrium agree in both precisions.
func bothOverhangProperties[T Float](t *testing.T) {
	for _, ends := range [][2]T{{2, 1}, {0, 0}, {0, 2}, {4, 4}} {
		l, r := ends[0], ends[1]
		length := l + 6 + r
		for _, a := range []T{0, l, l + 2, l + 6, length} {
			for _, p := range []T{-3, 0, 3} {
				b, _ := NewOverhangBothPoint(l, 6, r, a, p)
				mirror, _ := NewOverhangBothPoint(r, 6, l, length-a, p)
				re := rowReactions(t, b)
				rowClose(t, re[0]+re[1], p, 30, 16)
				rowClose(t, re[1]*6, p*(a-l), 300, 16)
				for _, x := range []T{l, l + 6} {
					rowClose(t, rowAt(t, b, x, 2, 4)[3], 0, 0, 16)
				}
				for _, x := range []T{0, 0.5, 3, 5.5, length, a} {
					y, z := rowAt(t, b, x, 2, 4), rowAt(t, mirror, length-x, 2, 4)
					if x != a && x != l && x != l+6 {
						rowClose(t, y[0], -z[0], 30, 16)
					}
					for j, sign := range [4]T{0, 1, -1, 1} {
						if j > 0 {
							rowClose(t, y[j], sign*z[j], 1000, 16)
						}
					}
				}
			}
		}
		bothUniformProperties(t, l, r)
	}
}

func bothUniformProperties[T Float](t *testing.T, l, r T) {
	b, _ := NewOverhangBothUniform(l, 6, r, 3)
	mirror, _ := NewOverhangBothUniform(r, 6, l, 3)
	re := rowReactions(t, b)
	total := 3 * b.Length()
	rowClose(t, re[0]+re[1], total, abs(re[0])+abs(re[1])+abs(total), 16)
	want := total * ((6 + r - l) / 2)
	rowClose(t, re[1]*6, want, abs(re[1]*6)+abs(want), 16)
	for _, x := range []T{l, l + 6} {
		rowClose(t, rowAt(t, b, x, 2, 4)[3], 0, 0, 16)
	}
	for _, x := range []T{0, 0.5, 3, 5.5, b.Length()} {
		y, z := rowAt(t, b, x, 2, 4), rowAt(t, mirror, b.Length()-x, 2, 4)
		for j, sign := range [4]T{-1, 1, -1, 1} {
			if j == 0 && (x == l || x == l+6) {
				continue
			}
			rowClose(t, y[j], sign*z[j], abs(y[j])+abs(z[j]), 16)
		}
		if l == 0 && r == 0 {
			u, _ := NewSimpleUniform(T(6), T(3))
			if y != rowAt(t, u, x, 2, 4) {
				t.Fatal("zero overhang limit", y)
			}
		}
	}
}

func TestOverhangBothPointOverhangBothUniformProperties(t *testing.T) {
	bothOverhangProperties[float64](t)
	bothOverhangProperties[float32](t)
}

// Given reaction fixture inputs, when forces and moments are summed, then statics holds independently of the oracle.
func rowEquilibrium[T Float](t *testing.T, name string, c []T, r Reactions[T]) {
	t.Helper()
	// Use float64 for property arithmetic, as the Rust replay does, after constructor inputs are rounded to T.
	v := make([]float64, len(c))
	for j := range c {
		v[j] = float64(c[j])
	}
	a, b, span := float64(r.ForceA), float64(r.ForceB), v[0]
	var total, moment float64
	switch name {
	case "overhang_point":
		total, moment = v[2], -v[2]*v[1]
	case "overhang_uniform":
		total = v[2] * (v[0] + v[1])
		moment = total * (v[0] - v[1]) / 2
	case "simple_partial_uniform":
		total = v[3] * (v[2] - v[1])
		moment = total * ((v[1] + v[2]) / 2)
	case "simple_triangular":
		total = v[1] * v[0] / 2
		moment = total * (2 * v[0] / 3)
	default:
		return
	}
	eps := float64(epsilon[T]())
	if abs(a+b-total) > 16*eps*(abs(a)+abs(b)+abs(total)) {
		t.Fatalf("%s force equilibrium for %v", name, c)
	}
	force := b
	if name == "overhang_point" || name == "overhang_uniform" {
		force = a
	}
	if abs(force*span-moment) > 16*eps*(abs(force*span)+abs(moment)) {
		t.Fatalf("%s moment equilibrium for %v", name, c)
	}
}

// Given right-overhang and simple-span fixtures, when the unused overhangs vanish, then both-overhang responses match.
func bothOverhangLimits[T Float](t *testing.T) {
	path := "../tests/fixtures/" + fixtureFile[T]()
	for _, tc := range []struct {
		name  string
		build func([]T) (Beam[T], error)
	}{
		{"overhang_uniform", func(c []T) (Beam[T], error) { return NewOverhangBothUniform(0, c[0], c[1], c[2]) }},
		{"overhang_point", func(c []T) (Beam[T], error) { return NewOverhangBothPoint(0, c[0], c[1], c[0]+c[1], c[2]) }},
		{"simple_point", func(c []T) (Beam[T], error) { return NewOverhangBothPoint(0, c[0], 0, c[1], c[2]) }},
	} {
		for _, what := range []string{"reactions", "at"} {
			replayFile(t, path, tc.name, what, func(c, a []T) ([]T, error) {
				b, err := tc.build(c)
				if err != nil {
					return nil, err
				}
				if what == "reactions" {
					r, err := b.Reactions()
					return []T{r.ForceA, r.ForceB, r.MomentA, r.MomentB}, err
				}
				r, err := b.At(a[0], a[1], a[2])
				return []T{r.Shear, r.Moment, r.Slope, r.Deflection}, err
			})
		}
	}
}

func TestOverhangBothPointOverhangBothUniformLimits(t *testing.T) {
	bothOverhangLimits[float64](t)
	bothOverhangLimits[float32](t)
}
