package beams

import "testing"

func simpleDistributedReplay[T Float](t *testing.T) {
	pa, tr := 331, 141
	if is32[T]() {
		pa, tr = 322, 140
	}
	path := "../tests/fixtures/" + fixtureFile[T]()
	rowReplay(t, "simple_partial_uniform", path, func(c []T) (Beam[T], error) { return NewSimplePartialUniform(c[0], c[1], c[2], c[3]) }, [4][2]int{{12, 12}, {22, 0}, {pa, 9}, {}})
	rowReplay(t, "simple_triangular", path, func(c []T) (Beam[T], error) { return NewSimpleTriangular(c[0], c[1]) }, [4][2]int{{6, 6}, {12, 0}, {tr, 9}, {14, 2}})
}

// Given both precisions of generated fixtures, when replayed, then oracle bounds and error tags hold.
func TestSimplePartialUniformSimpleTriangularReplay(t *testing.T) {
	simpleDistributedReplay[float64](t)
	simpleDistributedReplay[float32](t)
}

// Given positions away from load boundaries, when differenced, then dM/dx=V.
func TestSimplePartialUniformSimpleTriangularDerivatives(t *testing.T) {
	p, _ := NewSimplePartialUniform(8.0, 2.0, 6.0, 3.0)
	tr, _ := NewSimpleTriangular(8.0, 3.0)
	for _, b := range []Beam[float64]{p, tr} {
		vmax := max(abs(rowAt(t, b, 0, 3, 0.5)[0]), abs(rowAt(t, b, 8, 3, 0.5)[0]))
		rowMomentDerivative(t, b, []float64{0.5, 2.5, 4, 5.5, 7.5}, vmax)
	}
}

func distributedLinearity[T Float](t *testing.T) {
	for _, w := range []T{-3, 0, 3} {
		p, _ := NewSimplePartialUniform(T(8), T(2), T(6), w)
		p2, _ := NewSimplePartialUniform(T(8), T(2), T(6), 2*w)
		tr, _ := NewSimpleTriangular(T(8), w)
		tr2, _ := NewSimpleTriangular(T(8), 2*w)
		xs := []T{0, 0.5, 2, 2.5, 4, 6, 7.5, 8}
		rowDoubling(t, p, p2, xs)
		rowDoubling(t, tr, tr2, xs)
	}
}

// Given either distributed load, when doubled, then all reactions and response fields double exactly.
func TestSimplePartialUniformSimpleTriangularLinearity(t *testing.T) {
	distributedLinearity[float64](t)
	distributedLinearity[float32](t)
}

func distributedUniformLimits[T Float](t *testing.T) {
	for _, w := range []T{-3, 0, 3} {
		u, _ := NewSimpleUniform(T(8), w)
		p, _ := NewSimplePartialUniform(T(8), T(0), T(8), w)
		tr, _ := NewSimpleTriangular(T(8), w)
		var scale [4]T
		for j := 0; j <= 128; j++ {
			for _, b := range []Beam[T]{u, p, tr} {
				for k, v := range rowAt(t, b, T(j)/16, 3, 0.5) {
					scale[k] = max(scale[k], abs(v))
				}
			}
		}
		for _, x := range []T{0, 0.5, 2, 4, 6, 7.5, 8} {
			a, b := rowAt(t, u, x, 3, 0.5), rowAt(t, p, x, 3, 0.5)
			c, d := rowAt(t, tr, x, 3, 0.5), rowAt(t, tr, 8-x, 3, 0.5)
			for k := range a {
				rowClose(t, a[k], b[k], scale[k], 64)
				if k == 1 || k == 3 {
					rowClose(t, c[k]+d[k], a[k], scale[k], 64)
				}
			}
		}
		if rowReactions(t, u) != rowReactions(t, p) {
			t.Fatal("uniform reaction limit")
		}
	}
}

// Given a full partial load and reflected triangular loads, when sampled, then they recover the uniform load.
func TestSimplePartialUniformSimpleTriangularUniformLimits(t *testing.T) {
	distributedUniformLimits[float64](t)
	distributedUniformLimits[float32](t)
}
