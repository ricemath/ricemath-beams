package beams

import (
	"math"
	"testing"
)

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
				return []T{r.ForceA, r.ForceB, r.MomentA, r.MomentB}, err
			case "at":
				r, err := b.At(a[0], a[1], a[2])
				return []T{r.Shear, r.Moment, r.Slope, r.Deflection}, err
			default:
				r, err := b.(ClosedFormExtremes[T]).Extremes(a[0], a[1])
				return []T{r.Moment.Value, r.Moment.X, r.Deflection.Value, r.Deflection.X}, err
			}
		})
		t.Logf("%s %s %s: rows=%d errors=%d max_err=%g", name, path, what, report.rows, report.errors, report.maxErr)
		if report.rows != counts[j][0] || report.errors != counts[j][1] {
			t.Fatalf("%s %s counts: %+v", name, what, report)
		}
		if what == "reactions" {
			rowEquilibrium[T](t, name, report)
		}
	}
}

func rowEquilibrium[T Float](t *testing.T, name string, r replayReport) {
	t.Helper()
	for _, v := range r.values {
		c, y := v.ctor, v.y
		var force, moment, span float64
		switch name {
		case "overhang_point":
			force, moment, span = c[2], -c[2]*c[1], c[0]
		case "overhang_uniform":
			force = c[2] * (c[0] + c[1])
			moment = force * (c[0] - c[1]) / 2
			span = c[0]
		case "simple_partial_uniform":
			force = c[3] * (c[2] - c[1])
			moment = force * ((c[0] - c[1]) + (c[0] - c[2])) / 2
			span = c[0]
		case "simple_triangular":
			force = c[1] * c[0] / 2
			moment = force * c[0] / 3
			span = c[0]
		default:
			continue
		}
		for _, pair := range [][2]float64{{y[0] + y[1], force}, {y[0] * span, moment}} {
			if math.Abs(pair[0]-pair[1]) > 16*float64(epsilon[T]())*(math.Abs(pair[0])+math.Abs(pair[1])) {
				t.Fatal(name, c, y)
			}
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
	rowReplay(t, "overhang_both_uniform", "../tests/data/overhang_both_uniform"+suffix, func(c []T) (Beam[T], error) { return NewOverhangBothUniform(c[0], c[1], c[2], c[3]) }, [4][2]int{{4, 4}, {8, 0}, {11, 2}, {}})
	rowReplay(t, "overhang_both_point", "../tests/data/overhang_both_point"+suffix, func(c []T) (Beam[T], error) { return NewOverhangBothPoint(c[0], c[1], c[2], c[3], c[4]) }, [4][2]int{{5, 5}, {9, 0}, {12, 2}, {}})
}

// Given generated fixtures, when all four overhang types run, then oracle values and errors match.
func TestOverhangPointOverhangUniformOverhangBothUniformOverhangBothPointReplay(t *testing.T) {
	overhangReplays[float64](t)
	overhangReplays[float32](t)
}

func rowResponse[T Float](t *testing.T, b Beam[T], x, e, i T) Response[T] {
	t.Helper()
	r, err := b.At(x, e, i)
	if err != nil {
		t.Fatal(err)
	}
	return r
}

func rowDoubling[T Float](t *testing.T, a, b Beam[T], xs []float64) {
	t.Helper()
	r, err := a.Reactions()
	if err != nil {
		t.Fatal(err)
	}
	s, err := b.Reactions()
	if err != nil {
		t.Fatal(err)
	}
	if s != (Reactions[T]{2 * r.ForceA, 2 * r.ForceB, 2 * r.MomentA, 2 * r.MomentB}) {
		t.Fatal(r, s)
	}
	for _, x := range xs {
		r := rowResponse(t, a, T(x), T(2), T(2))
		s := rowResponse(t, b, T(x), T(2), T(2))
		if s != (Response[T]{2 * r.Shear, 2 * r.Moment, 2 * r.Slope, 2 * r.Deflection}) {
			t.Fatal(x, r, s)
		}
	}
}

func overhangProperties[T Float](t *testing.T) {
	p, _ := NewOverhangPoint(T(6), T(2), T(3))
	p2, _ := NewOverhangPoint(T(6), T(2), T(6))
	u, _ := NewOverhangUniform(T(6), T(2), T(3))
	u2, _ := NewOverhangUniform(T(6), T(2), T(6))
	for _, pair := range [][2]Beam[T]{{p, p2}, {u, u2}} {
		rowDoubling(t, pair[0], pair[1], []float64{0, 1, 3, 5, 6, 7, 8})
		for _, x := range []T{0, 6} {
			if rowResponse(t, pair[0], x, T(2), T(4)).Deflection != 0 {
				t.Fatal("support", x)
			}
		}
		tip := rowResponse(t, pair[0], T(8), T(2), T(4))
		if tip.Moment != 0 || tip.Shear != 0 {
			t.Fatal(tip)
		}
	}
}

// Given doubled loads and supports, when sampled, then responses double and boundary values vanish.
func TestOverhangPointOverhangUniformProperties(t *testing.T) {
	overhangProperties[float64](t)
	overhangProperties[float32](t)
}

func rowDerivative(t *testing.T, b Beam[float64], xs []float64, scale float64) {
	t.Helper()
	h := b.Length() / 1024
	for _, x := range xs {
		lo := rowResponse(t, b, x-h, 2.0, 4.0)
		hi := rowResponse(t, b, x+h, 2.0, 4.0)
		mid := rowResponse(t, b, x, 2.0, 4.0)
		if math.Abs((hi.Moment-lo.Moment)/(2*h)-mid.Shear) > 1e-5*scale {
			t.Fatal(x, lo, hi, mid)
		}
	}
}

// Given interior positions, when moment is differenced, then dM/dx equals shear.
func TestOverhangPointOverhangUniformMomentDerivative(t *testing.T) {
	p, _ := NewOverhangPoint(6.0, 2, 3)
	u, _ := NewOverhangUniform(6.0, 2, 3)
	rowDerivative(t, p, []float64{0.5, 2, 4, 6.5, 7.5}, 3)
	rowDerivative(t, u, []float64{0.5, 2, 4, 6.5, 7.5}, 10)
}
