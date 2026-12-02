package beams

import (
	"math"
	"testing"
)

func proppedPointOf[T Float](c []T) (ProppedPoint[T], error) {
	return NewProppedPoint(c[0], c[1], c[2])
}

func proppedUniformOf[T Float](c []T) (ProppedUniform[T], error) {
	return NewProppedUniform(c[0], c[1])
}

// Given generated fixtures, when propped beams are replayed, then values and errors match in both precisions.
func TestProppedUniformReplay(t *testing.T) {
	replayCounts(t, replayBeam(t, "propped_uniform", proppedUniformOf[float64]), [4][2]int{{6, 6}, {12, 0}, {141, 9}, {14, 2}})
	replayCounts(t, replayBeam(t, "propped_uniform", proppedUniformOf[float32]), [4][2]int{{6, 6}, {12, 0}, {140, 9}, {14, 2}})
}

func beamResult[T Float](b Beam[T], a []T, what string) ([]T, error) {
	if what == "new" {
		return nil, nil
	}
	if what == "reactions" {
		r, err := b.Reactions()
		return []T{r.ForceA, r.ForceB, r.MomentA, r.MomentB}, err
	}
	r, err := b.At(a[0], a[1], a[2])
	return []T{r.Shear, r.Moment, r.Slope, r.Deflection}, err
}

func replayProppedPoint[T Float](t *testing.T, atRows int) {
	t.Helper()
	for j, what := range []string{"new", "reactions", "at"} {
		r := replay[T](t, "propped_point", what, func(c, a []T) ([]T, error) {
			b, err := proppedPointOf(c)
			if err != nil {
				return nil, err
			}
			return beamResult[T](b, a, what)
		})
		want := [][2]int{{9, 9}, {23, 0}, {atRows, 9}}[j]
		if r.rows != want[0] || r.errors != want[1] || r.maxErr >= 4 {
			t.Fatal(r, want)
		}
	}
}

func TestProppedPointReplay(t *testing.T) {
	replayProppedPoint[float64](t, 318)
	replayProppedPoint[float32](t, 303)
}

func partialReplay[T Float](t *testing.T) {
	t.Helper()
	file := "propped_partial_uniform.tsv"
	if is32[T]() {
		file = "propped_partial_uniform_f32.tsv"
	}
	total, errs := 0, 0
	for _, what := range []string{"new", "reactions", "at"} {
		r := replayFile[T](t, "../tests/data/"+file, "propped_partial_uniform", what, func(c, a []T) ([]T, error) {
			b, err := NewProppedPartialUniform(c[0], c[1], c[2], c[3])
			if err != nil {
				return nil, err
			}
			return beamResult[T](b, a, what)
		})
		total += r.rows
		errs += r.errors
	}
	if total != 23 || errs != 9 {
		t.Fatal(total, errs)
	}
	for _, what := range []string{"reactions", "at"} {
		replay[T](t, "propped_uniform", what, func(c, a []T) ([]T, error) {
			b, err := NewProppedPartialUniform(c[0], 0, c[0], c[1])
			if err != nil {
				return nil, err
			}
			return beamResult[T](b, a, what)
		})
	}
}

func TestProppedPartialUniformReplay(t *testing.T) {
	partialReplay[float64](t)
	partialReplay[float32](t)
}

// Given partial loads, when split and summed, then additivity, equilibrium and support constraints hold.
func partialProperties[T Float](t *testing.T) {
	t.Helper()
	close := func(a, b T) {
		t.Helper()
		if abs(a-b) > 16*epsilon[T]()*(abs(a)+abs(b)+1) {
			t.Fatal(a, b)
		}
	}
	for _, ab := range [][2]T{{0, 8}, {2, 6}, {0, 1}, {7, 8}} {
		a, b := ab[0], ab[1]
		all, _ := NewProppedPartialUniform(T(8), a, b, T(3))
		l, _ := NewProppedPartialUniform(T(8), a, (a+b)/2, T(3))
		r, _ := NewProppedPartialUniform(T(8), (a+b)/2, b, T(3))
		react, err := all.Reactions()
		if err != nil {
			t.Fatal(err)
		}
		close(react.ForceA+react.ForceB, 3*(b-a))
		close(T(react.ForceB*8)-react.MomentA, 3*(b-a)*(a+b)/2)
		start, err := all.At(0, 2, 4)
		if err != nil {
			t.Fatal(err)
		}
		end, err := all.At(8, 2, 4)
		if err != nil {
			t.Fatal(err)
		}
		if start.Slope != 0 || start.Deflection != 0 || end.Moment != 0 || end.Deflection != 0 {
			t.Fatal(start, end)
		}
		for _, what := range []string{"reactions", "at"} {
			for _, x := range []T{0, a, (a + b) / 2, b, 8} {
				y, err := beamResult[T](all, []T{x, 2, 4}, what)
				if err != nil {
					t.Fatal(err)
				}
				yl, err := beamResult[T](l, []T{x, 2, 4}, what)
				if err != nil {
					t.Fatal(err)
				}
				yr, err := beamResult[T](r, []T{x, 2, 4}, what)
				if err != nil {
					t.Fatal(err)
				}
				for j := range y {
					close(y[j], yl[j]+yr[j])
				}
			}
		}
	}
}

func TestProppedPartialUniformProperties(t *testing.T) {
	partialProperties[float64](t)
	partialProperties[float32](t)
}

// Given propped point and uniform loads, when sampled, then equilibrium, derivatives, doubling and supports hold.
func TestProppedPointUniformProperties(t *testing.T) {
	p, _ := NewProppedPoint(8.0, 3, 12)
	u, _ := NewProppedUniform(8.0, 2)
	p2, _ := NewProppedPoint(8.0, 3, 24)
	u2, _ := NewProppedUniform(8.0, 4)
	for j, b := range []Beam[float64]{p, u} {
		r, err := b.Reactions()
		if err != nil {
			t.Fatal(err)
		}
		force, loadMoment := []float64{12, 16}[j], []float64{60, 64}[j]
		if math.Abs(r.ForceA+r.ForceB-force) > 1e-13 || math.Abs(r.MomentA+float64(r.ForceA*8)-loadMoment) > 1e-12 {
			t.Fatal(r)
		}
		left, err := b.At(0, 1, 1)
		left = must(t, left, err)
		right, err := b.At(8, 1, 1)
		right = must(t, right, err)
		if left.Slope != 0 || left.Deflection != 0 || right.Moment != 0 || right.Deflection != 0 {
			t.Fatal(left, right)
		}
		doubled := []Beam[float64]{p2, u2}[j]
		rr, err := doubled.Reactions()
		if err != nil || rr != (Reactions[float64]{2 * r.ForceA, 2 * r.ForceB, 2 * r.MomentA, 2 * r.MomentB}) {
			t.Fatal(rr, err)
		}
		for _, x := range []float64{1, 2, 4, 5.5, 7} {
			h := 8.0 / 1024
			lo, err := b.At(x-h, 1, 1)
			lo = must(t, lo, err)
			hi, err := b.At(x+h, 1, 1)
			hi = must(t, hi, err)
			mid, err := b.At(x, 1, 1)
			mid = must(t, mid, err)
			if math.Abs((hi.Moment-lo.Moment)/(2*h)-mid.Shear) > 1e-5*16 {
				t.Fatal(x, mid)
			}
			two, err := doubled.At(x, 1, 1)
			two = must(t, two, err)
			if two != (Response[float64]{2 * mid.Shear, 2 * mid.Moment, 2 * mid.Slope, 2 * mid.Deflection}) {
				t.Fatal(two, mid)
			}
		}
	}
}
