package beams

import "testing"

func partialCantileverOf[T Float](c []T) (CantileverPartialUniform[T], error) {
	return NewCantileverPartialUniform(c[0], c[1], c[2], c[3])
}

func triangularCantileverOf[T Float](c []T) (CantileverTriangular[T], error) {
	return NewCantileverTriangular(c[0], c[1])
}

// Given generated fixtures, when replayed, then both distributed cantilevers meet route O.
func TestCantileverPartialUniformReplay(t *testing.T) {
	replayCounts(t, replayBeam(t, "cantilever_partial_uniform", partialCantileverOf[float64]), [4][2]int{{12, 12}, {22, 0}, {331, 9}, {24, 2}})
	replayCounts(t, replayBeam(t, "cantilever_partial_uniform", partialCantileverOf[float32]), [4][2]int{{12, 12}, {22, 0}, {314, 9}, {23, 2}})
}

func TestCantileverTriangularReplay(t *testing.T) {
	replayCounts(t, replayBeam(t, "cantilever_triangular", triangularCantileverOf[float64]), [4][2]int{{6, 6}, {12, 0}, {141, 9}, {14, 2}})
	replayCounts(t, replayBeam(t, "cantilever_triangular", triangularCantileverOf[float32]), [4][2]int{{6, 6}, {12, 0}, {140, 9}, {14, 2}})
}

