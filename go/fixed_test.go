package beams

import "testing"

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

// Given a full-width partial load, when evaluated, then it equals the uniform fixed beam.
func TestFixedPartialUniform(t *testing.T) {
	p, err := NewFixedPartialUniform(8.0, 0, 8, 2.5)
	if err != nil {
		t.Fatal(err)
	}
	u, err := NewFixedUniform(8.0, 2.5)
	if err != nil {
		t.Fatal(err)
	}
	for _, x := range []float64{0, 1, 4, 7, 8} {
		a, err := p.At(x, 3, 0.5)
		a = must(t, a, err)
		b, err := u.At(x, 3, 0.5)
		b = must(t, b, err)
		if a != b {
			t.Fatal(x, a, b)
		}
	}
}
