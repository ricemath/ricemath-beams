package beams

import "testing"

// Given generated fixtures, when replayed, then simple and propped beams match in both precisions.
func TestProppedPointSimplePointReplay(t *testing.T) {
	portReplays[float64](t)
	portReplays[float32](t)
}
