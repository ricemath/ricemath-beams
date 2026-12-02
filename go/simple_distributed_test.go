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
