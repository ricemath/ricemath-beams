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

// Given distributed cantilevers, when differentiated and doubled, then shear and boundary conditions hold.
func TestCantileverPartialUniformAndCantileverTriangularProperties(t *testing.T) {
	p, _ := NewCantileverPartialUniform(8.0, 2, 6, 2.5)
	u, _ := NewCantileverTriangular(8.0, 2.5)
	for _, b := range []Beam[float64]{p, u} {
		rowDerivative(t, b, []float64{0.5, 1.5, 3, 5.5, 7.5})
	}
	distributedProperties[float64](t)
	distributedProperties[float32](t)
}
func distributedProperties[T Float](t *testing.T) {
	t.Helper()
	p, _ := NewCantileverPartialUniform(T(8), 2, 6, 2.5)
	p2, _ := NewCantileverPartialUniform(T(8), 2, 6, 5)
	u, _ := NewCantileverTriangular(T(8), 2.5)
	u2, _ := NewCantileverTriangular(T(8), 5)
	for _, pair := range [][2]Beam[T]{{p, p2}, {u, u2}} {
		rowScaling(t, pair[0], pair[1], false)
		tip, err := pair[0].At(8, 3, 0.5)
		if err != nil || tip.Shear != 0 || tip.Moment != 0 {
			t.Fatal(tip, err)
		}
	}
	a, err := p.At(6, 3, 0.5)
	if err != nil {
		t.Fatal(err)
	}
	for _, x := range []T{7, 8} {
		b, err := p.At(x, 3, 0.5)
		if err != nil || b.Shear != 0 || b.Moment != 0 || b.Slope != a.Slope {
			t.Fatal(b, err)
		}
	}
}
