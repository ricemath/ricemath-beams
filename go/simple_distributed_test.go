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

// Given positions away from load boundaries, when moment is differenced, then shear matches.
func TestSimplePartialUniformSimpleTriangularDerivatives(t *testing.T) {
	p, _ := NewSimplePartialUniform(8.0, 2, 6, 3)
	tr, _ := NewSimpleTriangular(8.0, 3)
	for _, b := range []Beam[float64]{p, tr} {
		rowDerivative(t, b, []float64{0.5, 2.5, 4, 5.5, 7.5}, 8)
	}
}

func distributedLinearity[T Float](t *testing.T) {
	for _, w := range []T{-3, 0, 3} {
		p, _ := NewSimplePartialUniform(T(8), T(2), T(6), w)
		p2, _ := NewSimplePartialUniform(T(8), T(2), T(6), 2*w)
		tr, _ := NewSimpleTriangular(T(8), w)
		tr2, _ := NewSimpleTriangular(T(8), 2*w)
		rowDoubling(t, p, p2, []float64{0, 0.5, 2, 2.5, 4, 6, 7.5, 8})
		rowDoubling(t, tr, tr2, []float64{0, 0.5, 2, 2.5, 4, 6, 7.5, 8})
	}
}

// Given positive, negative and zero loads, when doubled, then all reaction and response fields double.
func TestSimplePartialUniformSimpleTriangularLinearity(t *testing.T) {
	distributedLinearity[float64](t)
	distributedLinearity[float32](t)
}

func distributedLimits[T Float](t *testing.T) {
	for _, w := range []T{-3, 0, 3} {
		u, _ := NewSimpleUniform(T(8), w)
		p, _ := NewSimplePartialUniform(T(8), T(0), T(8), w)
		tr, _ := NewSimpleTriangular(T(8), w)
		var scale [4]T
		fields := func(b Beam[T], x T) [4]T {
			r := rowResponse(t, b, x, T(3), T(0.5))
			return [4]T{r.Shear, r.Moment, r.Slope, r.Deflection}
		}
		for j := 0; j <= 128; j++ {
			for _, b := range []Beam[T]{u, p, tr} {
				for k, v := range fields(b, T(j)/16) {
					scale[k] = max(scale[k], abs(v))
				}
			}
		}
		for _, x := range []T{0, 0.5, 2, 4, 6, 7.5, 8} {
			a, b, c, d := fields(u, x), fields(p, x), fields(tr, x), fields(tr, 8-x)
			for k := range a {
				tol := 64 * epsilon[T]() * scale[k]
				if abs(a[k]-b[k]) > tol || ((k == 1 || k == 3) && abs(c[k]+d[k]-a[k]) > tol) {
					t.Fatal(x, k, a, b, c, d)
				}
			}
		}
		a, _ := u.Reactions()
		b, _ := p.Reactions()
		if a != b {
			t.Fatal(a, b)
		}
	}
}

// Given a full partial load and reflected triangles, when combined, then the uniform solution is recovered.
func TestSimplePartialUniformSimpleTriangularUniformLimits(t *testing.T) {
	distributedLimits[float64](t)
	distributedLimits[float32](t)
}
