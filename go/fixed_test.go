package beams

import (
	"math"
	"testing"
)

func fixedPointOf[T Float](c []T) (FixedPoint[T], error)     { return NewFixedPoint(c[0], c[1], c[2]) }
func fixedUniformOf[T Float](c []T) (FixedUniform[T], error) { return NewFixedUniform(c[0], c[1]) }

// Given generated fixtures, when replayed, then fixed beams meet route O in both precisions.
func TestFixedPointReplay(t *testing.T) {
	replayCounts(t, replayBeam(t, "fixed_point", fixedPointOf[float64]), [4][2]int{{9, 9}, {23, 0}, {318, 9}, {21, 2}})
	replayCounts(t, replayBeam(t, "fixed_point", fixedPointOf[float32]), [4][2]int{{9, 9}, {23, 0}, {304, 9}, {20, 2}})
}
func TestFixedUniformReplay(t *testing.T) {
	replayCounts(t, replayBeam(t, "fixed_uniform", fixedUniformOf[float64]), [4][2]int{{6, 6}, {12, 0}, {141, 9}, {14, 2}})
	replayCounts(t, replayBeam(t, "fixed_uniform", fixedUniformOf[float32]), [4][2]int{{6, 6}, {12, 0}, {139, 9}, {14, 2}})
}

// Given partial uniform fixtures, when evaluated without a search port, then constructor, reactions and response match.
func TestFixedPartialUniformReplay(t *testing.T) {
	fixedPartialReplay[float64](t)
	fixedPartialReplay[float32](t)
}
func fixedPartialReplay[T Float](t *testing.T) {
	t.Helper()
	for _, what := range []string{"new", "reactions", "at"} {
		replay(t, "fixed_partial_uniform", what, func(c, a []T) ([]T, error) {
			b, err := NewFixedPartialUniform(c[0], c[1], c[2], c[3])
			if err != nil || what == "new" {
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

// Given fixed beams, when differentiated and doubled, then shear, scaling and fixed ends hold.
func TestFixedPointAndFixedUniformProperties(t *testing.T) {
	p, _ := NewFixedPoint(8.0, 3, 4)
	p2, _ := NewFixedPoint(8.0, 3, 8)
	u, _ := NewFixedUniform(8.0, 1.25)
	u2, _ := NewFixedUniform(8.0, 2.5)
	for _, pair := range [][2]Beam[float64]{{p, p2}, {u, u2}} {
		rowScaling(t, pair[0], pair[1], true)
		rowDerivative(t, pair[0], []float64{1, 2, 4.5, 6, 7})
	}
}

func fixedZero(t *testing.T, v, scale float64) {
	t.Helper()
	if math.Abs(v) > 64*0x1p-52*scale {
		t.Fatal(v, scale)
	}
}
func fixedMirror(t *testing.T, a, b Response[float64], scales [4]float64) {
	t.Helper()
	for j, v := range []float64{a.Shear + b.Shear, a.Moment - b.Moment, a.Slope + b.Slope, a.Deflection - b.Deflection} {
		fixedZero(t, v, scales[j])
	}
}

// Given mirrored fixed loads, when evaluated, then symmetry and Maxwell-Betti reciprocity hold.
func TestFixedPointAndFixedUniformMirrorBetti(t *testing.T) {
	p, _ := NewFixedPoint(8.0, 2.5, 5)
	q, _ := NewFixedPoint(8.0, 5.5, 5)
	u, _ := NewFixedUniform(8.0, 3)
	for _, pair := range [][2]Beam[float64]{{p, q}, {u, u}} {
		var scales [4]float64
		for _, b := range pair {
			for j := 0; j <= 256; j++ {
				r, err := b.At(8*float64(j)/256, 4, 2)
				r = must(t, r, err)
				for k, v := range []float64{r.Shear, r.Moment, r.Slope, r.Deflection} {
					scales[k] = max(scales[k], math.Abs(v))
				}
			}
		}
		for _, x := range []float64{0, 0.5, 1.25, 1.5, 2.5, 3, 3.25, 4, 6, 7.5, 8} {
			a, err := pair[0].At(x, 4, 2)
			a = must(t, a, err)
			b, err := pair[1].At(8-x, 4, 2)
			b = must(t, b, err)
			if x != 2.5 {
				fixedMirror(t, a, b, scales)
			}
			if x == 0 || x == 8 {
				fixedZero(t, a.Slope, scales[2])
				fixedZero(t, a.Deflection, scales[3])
			}
		}
	}
	ra, _ := p.Reactions()
	rb, _ := q.Reactions()
	for _, v := range [][2]float64{{ra.ForceA, rb.ForceB}, {ra.ForceB, rb.ForceA}, {ra.MomentA, rb.MomentB}, {ra.MomentB, rb.MomentA}} {
		fixedZero(t, v[0]-v[1], max(math.Abs(v[0]), math.Abs(v[1])))
	}
	for _, ab := range [][2]float64{{1, 6.5}, {2, 3.5}, {0.25, 7.75}, {4, 4}} {
		a, _ := NewFixedPoint(8.0, ab[0], 1)
		b, _ := NewFixedPoint(8.0, ab[1], 1)
		ar, err := a.At(ab[1], 4, 2)
		ar = must(t, ar, err)
		br, err := b.At(ab[0], 4, 2)
		br = must(t, br, err)
		fixedZero(t, ar.Deflection-br.Deflection, max(math.Abs(ar.Deflection), math.Abs(br.Deflection)))
	}
}
