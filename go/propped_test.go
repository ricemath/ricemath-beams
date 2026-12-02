package beams

import "testing"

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
