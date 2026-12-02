package beams

import "testing"

// Given propped fixtures, when replayed, then both precisions match the oracle.
func TestProppedPointProppedUniformProppedPartialUniformReplay(t *testing.T) {
	portReplays[float64](t)
	portReplays[float32](t)
}
