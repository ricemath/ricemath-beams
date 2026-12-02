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

