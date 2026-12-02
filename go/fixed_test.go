package beams

import (
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-beams-rust/go/internal/fixture"
)

func fixedPointOf[T Float](c []T) (FixedPoint[T], error)     { return NewFixedPoint(c[0], c[1], c[2]) }
func fixedUniformOf[T Float](c []T) (FixedUniform[T], error) { return NewFixedUniform(c[0], c[1]) }

// Given generated fixtures, when replayed, then fixed beams meet route O in both precisions.
func TestFixedPointReplay(t *testing.T) {
	rowReplay(t, "fixed_point", fixedPointOf[float64], [4][2]int{{9, 9}, {23, 0}, {318, 9}, {21, 2}})
	rowReplay(t, "fixed_point", fixedPointOf[float32], [4][2]int{{9, 9}, {23, 0}, {304, 9}, {20, 2}})
}

func TestFixedUniformReplay(t *testing.T) {
	rowReplay(t, "fixed_uniform", fixedUniformOf[float64], [4][2]int{{6, 6}, {12, 0}, {141, 9}, {14, 2}})
	rowReplay(t, "fixed_uniform", fixedUniformOf[float32], [4][2]int{{6, 6}, {12, 0}, {139, 9}, {14, 2}})
}

// Given partial uniform fixtures, when evaluated without a search port, then constructor, reactions and response match.
func TestFixedPartialUniformReplay(t *testing.T) {
	fixedPartialReplay[float64](t)
	fixedPartialReplay[float32](t)
}

func fixedPartialResult[T Float](c, a []T, what string) ([]T, error) {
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
}

func fixedPartialReplay[T Float](t *testing.T) {
	t.Helper()
	file := "fixed_partial_uniform.tsv"
	if is32[T]() {
		file = "fixed_partial_uniform_f32.tsv"
	}
	table, err := fixture.Read("../tests/data/" + file)
	if err != nil {
		t.Fatal(err)
	}
	counts := [3]int{}
	for _, r := range table.Rows {
		c, a, _ := strings.Cut(r[3], ";")
		y, err := fixedPartialResult(toT[T](parseList(t, c)), toT[T](parseList(t, a)), r[1])
		for j, what := range []string{"new", "reactions", "at"} {
			if r[1] == what {
				counts[j]++
			}
		}
		if tag, ok := strings.CutPrefix(r[4], "err:"); ok {
			if err == nil || errTag(err) != tag {
				t.Fatal(r, err)
			}
			continue
		}
		o, scale := parseList(t, r[4]), parseList(t, r[5])
		k, _, errK := fixture.Float(r[6])
		if err != nil || errK != nil || len(y) != len(o) {
			t.Fatal(r, err, errK)
		}
		for j, v := range y {
			if !isFinite(v) || math.Abs(float64(v)-o[j]) > k*float64(epsilon[T]())*scale[j] {
				t.Fatal(r, v)
			}
		}
	}
	if counts != [3]int{5, 8, 11} {
		t.Fatal(counts)
	}
	t.Logf("%s: new=%d reactions=%d at=%d", file, counts[0], counts[1], counts[2])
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
	for index, pair := range [][2]Beam[float64]{{p, q}, {u, u}} {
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
			if index == 1 || x != 2.5 {
				fixedMirror(t, a, b, scales)
			}
			if x == 0 || x == 8 {
				fixedZero(t, a.Slope, scales[2])
				fixedZero(t, a.Deflection, scales[3])
			}
		}
	}
	force, err := p.At(2.5, 4, 2)
	force = must(t, force, err)
	mirror, err := q.At(5.5, 4, 2)
	mirror = must(t, mirror, err)
	for _, v := range [][2]float64{{force.Moment, mirror.Moment}, {force.Slope, -mirror.Slope}, {force.Deflection, mirror.Deflection}} {
		fixedZero(t, v[0]-v[1], max(math.Abs(v[0]), math.Abs(v[1])))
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
