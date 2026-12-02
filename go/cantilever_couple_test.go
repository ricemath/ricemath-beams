package beams

import "testing"

func endCoupleOf[T Float](c []T) (CantileverEndCouple[T], error) {
	return NewCantileverEndCouple(c[0], c[1])
}

// Given generated fixtures, when replayed, then both precisions meet route O and equilibrium.
func TestCantileverEndCoupleReplay(t *testing.T) {
	replayCounts(t, replayBeam(t, "cantilever_end_couple", endCoupleOf[float64]), [4][2]int{{6, 6}, {12, 0}, {141, 9}, {14, 2}})
	replayCounts(t, replayBeam(t, "cantilever_end_couple", endCoupleOf[float32]), [4][2]int{{6, 6}, {12, 0}, {140, 9}, {14, 2}})
}

