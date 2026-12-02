//go:build cgo

package beamscgo

import (
	"errors"
	"math"
	"slices"
	"strings"
	"sync"
	"testing"

	beams "github.com/ricemath/ricemath-beams-rust/go"
	"github.com/ricemath/ricemath-beams-rust/go/internal/fixture"
)

func numbers[T beams.Float](t testing.TB, s string) []T {
	t.Helper()
	v, err := fixture.Floats(s, ",")
	if err != nil {
		t.Fatal(err)
	}
	out := make([]T, len(v))
	for i, x := range v {
		out[i] = T(x)
	}
	return out
}

func tag(err error) string {
	if err == nil {
		return ""
	}
	var in *beams.InvalidInputError
	var ln *beams.LengthMismatchError
	switch {
	case errors.As(err, &in):
		return "InvalidInput:" + in.Name
	case errors.As(err, &ln):
		return "LengthMismatch:" + ln.Name
	case errors.Is(err, beams.ErrNoValue):
		return "NoValue"
	}
	return err.Error()
}

func values[T beams.Float](r beams.Response[T], err error) ([]T, error) {
	return []T{r.Shear, r.Moment, r.Slope, r.Deflection}, err
}

func extrema[T beams.Float](r beams.Extremes[T], err error) ([]T, error) {
	return []T{r.Moment.Value, r.Moment.X, r.Deflection.Value, r.Deflection.X}, err
}

func reactions[T beams.Float](r beams.Reactions[T], err error) ([]T, error) {
	return []T{r.ForceA, r.ForceB, r.MomentA, r.MomentB}, err
}

func pureBeam[T beams.Float](kind int, c []T) (beams.Beam[T], error) {
	return []func() (beams.Beam[T], error){
		func() (beams.Beam[T], error) { return beams.NewSimplePoint(c[0], c[1], c[2]) },
		func() (beams.Beam[T], error) { return beams.NewSimpleUniform(c[0], c[1]) },
		func() (beams.Beam[T], error) { return beams.NewSimplePartialUniform(c[0], c[1], c[2], c[3]) },
		func() (beams.Beam[T], error) { return beams.NewSimpleTriangular(c[0], c[1]) },
		func() (beams.Beam[T], error) { return beams.NewSimpleCouple(c[0], c[1], c[2]) },
		func() (beams.Beam[T], error) { return beams.NewSimpleEndMoments(c[0], c[1], c[2]) },
		func() (beams.Beam[T], error) { return beams.NewCantileverPoint(c[0], c[1], c[2]) },
		func() (beams.Beam[T], error) { return beams.NewCantileverUniform(c[0], c[1]) },
		func() (beams.Beam[T], error) { return beams.NewCantileverEndCouple(c[0], c[1]) },
		func() (beams.Beam[T], error) { return beams.NewCantileverPartialUniform(c[0], c[1], c[2], c[3]) },
		func() (beams.Beam[T], error) { return beams.NewCantileverTriangular(c[0], c[1]) },
		func() (beams.Beam[T], error) { return beams.NewFixedPoint(c[0], c[1], c[2]) },
		func() (beams.Beam[T], error) { return beams.NewFixedUniform(c[0], c[1]) },
		func() (beams.Beam[T], error) { return beams.NewProppedPoint(c[0], c[1], c[2]) },
		func() (beams.Beam[T], error) { return beams.NewProppedUniform(c[0], c[1]) },
		func() (beams.Beam[T], error) { return beams.NewOverhangPoint(c[0], c[1], c[2]) },
		func() (beams.Beam[T], error) { return beams.NewOverhangUniform(c[0], c[1], c[2]) },
	}[kind]()
}

var beamNames = strings.Fields("simple_point simple_uniform simple_partial_uniform simple_triangular simple_couple simple_end_moments cantilever_point cantilever_uniform cantilever_end_couple cantilever_partial_uniform cantilever_triangular fixed_point fixed_uniform propped_point propped_uniform overhang_point overhang_uniform")

func loadsOf[T beams.Float](v []T) []beams.Load[T] {
	loads := make([]beams.Load[T], int(v[0]))
	for q := range loads {
		a := v[1+5*q : 6+5*q]
		loads[q] = []beams.Load[T]{beams.NewPointLoad(a[1], a[2]), beams.NewCoupleLoad(a[1], a[2]), beams.NewDistributedLoad(a[1], a[2], a[3], a[4])}[int(a[0])]
	}
	return loads
}

func runBeam[T beams.Float](name, what string, c, a []T, cgo bool) ([]T, error) {
	var b beams.Beam[T]
	var err error
	if name == "loaded_beam" || name == "loaded_beam_supports" {
		length, support, tail := c[0], beams.SupportsSimpleSimple, c[1:]
		if name == "loaded_beam_supports" {
			length, support, tail = c[1], beams.Supports(int(c[0])), c[2:]
		}
		if cgo {
			b, err = newLoadedBeam(length, support, loadsOf(tail))
		} else {
			b, err = beams.NewLoadedBeam(length, support, loadsOf(tail))
		}
	} else {
		for k, n := range beamNames {
			if n == name {
				if cgo {
					b, err = newBeam(k, c...)
				} else {
					b, err = pureBeam(k, c)
				}
			}
		}
	}
	if err != nil || what == "new" {
		return nil, err
	}
	switch what {
	case "reactions":
		return reactions(b.Reactions())
	case "at":
		return values(b.At(a[0], a[1], a[2]))
	default:
		if e, ok := b.(interface {
			Extremes(T, T) (beams.Extremes[T], error)
		}); ok {
			return extrema(e.Extremes(a[0], a[1]))
		}
		var couples []T
		if name == "simple_couple" {
			couples = []T{c[1]}
		}
		return extrema(beams.SearchExtremes(b, a[0], a[1], couples))
	}
}

func spansOf[T beams.Float](c []T) ([]beams.SpanLoad[T], []T) {
	s := make([]beams.SpanLoad[T], int(c[0]))
	for i := range s {
		s[i] = beams.SpanLoad[T]{Length: c[1+4*i], W: c[2+4*i], P: c[3+4*i], A: c[4+4*i]}
	}
	return s, c[1+4*len(s):]
}

func runFree[T beams.Float](name string, c []T, cgo bool) ([]T, error) {
	if strings.HasPrefix(name, "influence_") {
		if cgo {
			return scalarResult(influence[T](name, c))
		}
		switch name {
		case "influence_reaction_a":
			return scalarResult(beams.InfluenceReactionA(c[0], c[1]))
		case "influence_reaction_b":
			return scalarResult(beams.InfluenceReactionB(c[0], c[1]))
		case "influence_shear":
			return scalarResult(beams.InfluenceShear(c[0], c[1], c[2]))
		default:
			return scalarResult(beams.InfluenceMoment(c[0], c[1], c[2]))
		}
	}
	if strings.HasPrefix(name, "moving_") {
		return runMoving(name, c, cgo)
	}
	s, a := spansOf(c)
	if name == "continuous_at" {
		if cgo {
			return values(continuousAt(s, int(a[0]), a[1], a[2], a[3]))
		}
		return values(beams.ContinuousAt(s, int(a[0]), a[1], a[2], a[3]))
	}
	var r []beams.SpanEnds[T]
	var err error
	if cgo {
		r, err = continuousSpanEnds(s)
	} else {
		r, err = beams.ContinuousSpanEnds(s)
	}
	out := make([]T, 0, 4*len(r))
	for _, v := range r {
		out = append(out, v.MomentLeft, v.MomentRight, v.ShearLeft, v.ShearRight)
	}
	return out, err
}

func runMoving[T beams.Float](name string, c []T, cgo bool) ([]T, error) {
	offset := 1
	if name == "moving_max_moment_at" {
		offset = 2
	}
	train := c[offset:]
	n, ns := int(train[0]), int(train[1])
	ax, sp := train[2:2+n], train[2+n:2+n+ns]
	var r beams.MovingMoment[T]
	var err error
	switch {
	case cgo:
		r, err = moving(c[0], c[offset-1], ax, sp, offset == 2)
	case offset == 2:
		r, err = beams.MovingMaxMomentAt(c[0], c[1], ax, sp)
	default:
		r, err = beams.MovingMaxMoment(c[0], ax, sp)
	}
	return []T{r.Value, r.Section, r.Front}, err
}
func scalarResult[T beams.Float](v T, err error) ([]T, error) { return []T{v}, err }

// Given generated rows, when both implementations run, then errors and oracle bounds agree.
func TestAgreement(t *testing.T) {
	agreement[float64](t, "beams.tsv", 0x1p-52)
	agreement[float32](t, "beams_f32.tsv", 0x1p-23)
}

func agreement[T beams.Float](t *testing.T, file string, eps float64) {
	t.Helper()
	table, err := fixture.Read("../../tests/fixtures/" + file)
	if err != nil {
		t.Fatal(err)
	}
	rows, equal := 0, 0
	seen := map[string]int{}
	for _, r := range table.Rows {
		isBeam := strings.HasPrefix(r[0], "loaded_beam")
		for _, n := range beamNames {
			isBeam = isBeam || r[0] == n
		}
		if !isBeam && !slices.Contains(strings.Fields("influence_reaction_a influence_reaction_b influence_shear influence_moment moving_max_moment moving_max_moment_at continuous_at continuous_span_ends"), r[0]) {
			continue
		}
		ctor, call, _ := strings.Cut(r[3], ";")
		c, a := numbers[T](t, ctor), numbers[T](t, call)
		var y, z []T
		var ye, ze error
		if isBeam {
			y, ye = runBeam(r[0], r[1], c, a, false)
			z, ze = runBeam(r[0], r[1], c, a, true)
		} else {
			y, ye = runFree(r[0], c, false)
			z, ze = runFree(r[0], c, true)
		}
		rows++
		seen[r[0]+"/"+r[1]]++
		want, isErr := strings.CutPrefix(r[4], "err:")
		if tag(ye) != tag(ze) || (isErr && tag(ze) != want) || (!isErr && ze != nil) {
			t.Fatalf("%s %s %s errors: %v / %v; want %s", file, r[0], r[2], ye, ze, want)
		}
		if isErr {
			continue
		}
		if checkValues(t, r, y, z, eps) {
			equal++
		}
	}
	if len(seen) < 60 {
		t.Fatal("missing fixture coverage", seen)
	}
	t.Logf("%s: rows=%d equal-bit value rows=%d", file, rows, equal)
}

func checkValues[T beams.Float](t *testing.T, r []string, y, z []T, eps float64) bool {
	t.Helper()
	o, s := numbers[float64](t, r[4]), numbers[float64](t, r[5])
	k := numbers[float64](t, r[6])[0]
	if len(y) != len(o) || len(z) != len(o) {
		t.Fatalf("%s result lengths", r[0])
	}
	same := true
	for i := range y {
		v, w := float64(y[i]), float64(z[i])
		bound := k * eps * s[i]
		if math.IsNaN(v) || math.IsNaN(w) || math.IsInf(v, 0) || math.IsInf(w, 0) || math.Abs(v-o[i]) > bound || math.Abs(w-o[i]) > bound || math.Abs(v-w) > 2*bound {
			t.Fatalf("%s %s %s [%d]: %g / %g oracle %g bound %g", r[0], r[1], r[2], i, v, w, o[i], bound)
		}
		same = same && math.Float64bits(v) == math.Float64bits(w)
	}
	return same
}

// Given eight concurrent callers, when valid and invalid inputs alternate, then detail stays local.
func TestConcurrentCalls(t *testing.T) {
	var wg sync.WaitGroup
	for g := 0; g < 8; g++ {
		wg.Add(1)
		go func(g int) {
			defer wg.Done()
			for j := 0; j < 100; j++ {
				span, x := float64(g+1), float64(g)/2
				if g%2 == 1 {
					x = -1
				}
				want, we := beams.InfluenceReactionA(span, x)
				got, ge := InfluenceReactionA(span, x)
				if got != want || tag(ge) != tag(we) {
					t.Errorf("caller %d: %g %v / %g %v", g, got, ge, want, we)
				}
			}
		}(g)
	}
	wg.Wait()
}

func benchmarkArgs(b *testing.B, name string) []float64 {
	b.Helper()
	table, err := fixture.Read("../../tests/fixtures/beams.tsv")
	if err != nil {
		b.Fatal(err)
	}
	for _, r := range table.Rows {
		if r[0] == name && !strings.HasPrefix(r[4], "err:") {
			c, _, _ := strings.Cut(r[3], ";")
			return numbers[float64](b, c)
		}
	}
	b.Fatal("no good row")
	return nil
}

func benchContinuous(b *testing.B, f func([]beams.SpanLoad[float64]) ([]beams.SpanEnds[float64], error)) {
	s, _ := spansOf(benchmarkArgs(b, "continuous_span_ends"))
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		if _, err := f(s); err != nil {
			b.Fatal(err)
		}
	}
}

func benchInfluence(b *testing.B, f func(float64, float64) (float64, error)) {
	c := benchmarkArgs(b, "influence_reaction_a")
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		if _, err := f(c[0], c[1]); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkContinuousSpanEndsGo(b *testing.B) {
	benchContinuous(b, beams.ContinuousSpanEnds[float64])
}
func BenchmarkContinuousSpanEndsCgo(b *testing.B) { benchContinuous(b, ContinuousSpanEnds) }
func BenchmarkInfluenceReactionAGo(b *testing.B) {
	benchInfluence(b, beams.InfluenceReactionA[float64])
}
func BenchmarkInfluenceReactionACgo(b *testing.B) { benchInfluence(b, InfluenceReactionA) }

// Given checked beams and invalid array sizes, when C calls run, then search and detail fields remain correct.
func TestSearchAndBoundaries(t *testing.T) {
	b, err := NewSimplePoint(6, 2, 3)
	if err != nil {
		t.Fatal(err)
	}
	want, we := beams.SearchExtremes[float64](b, 1, 1, nil)
	got, ge := SearchExtremes(b, 1, 1, nil)
	if want != got || tag(we) != tag(ge) {
		t.Fatal(want, got, we, ge)
	}
	b32, err := NewSimplePointF32(6, 2, 3)
	if err != nil {
		t.Fatal(err)
	}
	want32, we := beams.SearchExtremes[float32](b32, 1, 1, nil)
	got32, ge := SearchExtremesF32(b32, 1, 1, nil)
	if want32 != got32 || tag(we) != tag(ge) {
		t.Fatal(want32, got32, we, ge)
	}
	_, err = SearchExtremes(b, 1, 1, []float64{-1})
	if tag(err) != "InvalidInput:couples" {
		t.Fatal(err)
	}
	_, err = ContinuousSpanEnds(make([]beams.SpanLoad[float64], 17))
	if tag(err) != "InvalidInput:spans" {
		t.Fatal(err)
	}
	_, err = ContinuousAt([]beams.SpanLoad[float64]{{Length: 1}}, -1, 0, 1, 1)
	if tag(err) != "InvalidInput:span" {
		t.Fatal(err)
	}
	_, err = MovingMaxMoment(6, []float64{1, 2}, nil)
	var mismatch *beams.LengthMismatchError
	if !errors.As(err, &mismatch) || mismatch.Name != "spacings" || mismatch.Expected != 1 || mismatch.Found != 0 {
		t.Fatal(err)
	}
}
