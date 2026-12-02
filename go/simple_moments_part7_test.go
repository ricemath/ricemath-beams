package beams

import (
	"errors"
	"math"
	"os"
	"regexp"
	"strings"
	"testing"
)

func part7Spans[T Float](c []T) ([]SpanLoad[T], []T) {
	n := fixtureSize(c[0])
	spans := make([]SpanLoad[T], n)
	for q := range spans {
		spans[q] = SpanLoad[T]{c[1+4*q], c[2+4*q], c[3+4*q], c[4+4*q]}
	}
	return spans, c[1+4*n:]
}

func part7ContinuousReplay[T Float](t *testing.T) {
	path := "../tests/fixtures/" + fixtureFile[T]()
	for _, name := range []string{"continuous_span_ends", "continuous_at"} {
		r := replayFile(t, path, name, "value", func(c, _ []T) ([]T, error) {
			s, a := part7Spans(c)
			if name == "continuous_at" {
				r, err := ContinuousAt(s, fixtureSize(a[0]), a[1], a[2], a[3])
				return []T{r.Shear, r.Moment, r.Slope, r.Deflection}, err
			}
			ends, err := ContinuousSpanEnds(s)
			var out []T
			for _, r := range ends {
				out = append(out, r.MomentLeft, r.MomentRight, r.ShearLeft, r.ShearRight)
			}
			return out, err
		})
		want, errs := 12, 4
		if name == "continuous_at" {
			want, errs = 115, 5
		}
		if r.rows != want || r.errors != errs {
			t.Fatal(name, r)
		}
	}
	suffix := ".tsv"
	if is32[T]() {
		suffix = "_f32.tsv"
	}
	rows, errs := 0, 0
	for _, what := range []string{"uniform", "point", "uplift", "error"} {
		r := replayFile(t, "../tests/data/continuous_extremes"+suffix, "continuous_extremes", what, func(c, a []T) ([]T, error) {
			s, _ := part7Spans(c)
			r, err := ContinuousExtremes(s, a[0], a[1])
			out := make([]T, 0, 4*len(r))
			for _, x := range r {
				out = append(out, x.Moment.Value, x.Moment.X, x.Deflection.Value, x.Deflection.X)
			}
			return out, err
		})
		rows += r.rows
		errs += r.errors
	}
	if rows != 80 || errs != 6 {
		t.Fatal(rows, errs)
	}
}

// Given generated fixtures, when all continuous APIs run, then values and error names match in both precisions.
func TestContinuousSpanEndsContinuousAtContinuousExtremesReplay(t *testing.T) {
	part7ContinuousReplay[float64](t)
	part7ContinuousReplay[float32](t)
}

func part7MomentsReplay[T Float](t *testing.T) {
	path := "../tests/fixtures/" + fixtureFile[T]()
	rowReplay(t, "simple_couple", path, func(c []T) (Beam[T], error) { return NewSimpleCouple(c[0], c[1], c[2]) }, [4][2]int{{9, 9}, {18, 0}, {252, 9}, {}})
	rowReplay(t, "simple_end_moments", path, func(c []T) (Beam[T], error) { return NewSimpleEndMoments(c[0], c[1], c[2]) }, [4][2]int{{8, 8}, {20, 0}, {229, 9}, {}})
}

// Given moment fixtures, when replayed, then constructors, reactions and responses meet the oracle bounds.
func TestSimpleCoupleSimpleEndMomentsReplay(t *testing.T) {
	part7MomentsReplay[float64](t)
	part7MomentsReplay[float32](t)
}

// Given Rust public free functions, when compared to the Go map, then their sets match exactly.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"influence_reaction_a": InfluenceReactionA[float64], "influence_reaction_b": InfluenceReactionB[float64],
		"influence_deflection": InfluenceDeflection[float64], "influence_slope": InfluenceSlope[float64],
		"influence_shear": InfluenceShear[float64], "influence_moment": InfluenceMoment[float64],
		"moving_max_moment_at": MovingMaxMomentAt[float64], "moving_max_moment": MovingMaxMoment[float64],
		"search_extremes": SearchExtremes[float64], "continuous_span_ends": ContinuousSpanEnds[float64],
		"continuous_at": ContinuousAt[float64], "continuous_extremes": ContinuousExtremes[float64],
	}
	re := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)`)
	for _, read := range []func() ([]byte, error){
		func() ([]byte, error) { return os.ReadFile("../src/continuous.rs") },
		func() ([]byte, error) { return os.ReadFile("../src/influence.rs") },
		func() ([]byte, error) { return os.ReadFile("../src/moving.rs") },
		func() ([]byte, error) { return os.ReadFile("../src/search.rs") },
	} {
		b, err := read()
		if err != nil {
			t.Fatal(err)
		}
		for _, m := range re.FindAllStringSubmatch(strings.SplitN(string(b), "#[cfg(test)]", 2)[0], -1) {
			if _, ok := ports[m[1]]; !ok {
				t.Error("missing Go function", m[1])
			}
			delete(ports, m[1])
		}
	}
	if len(ports) != 0 {
		t.Fatal("extra Go functions", ports)
	}
}

// Given invalid spans and call inputs, when checked, then errors.As preserves Rust input names and order.
func TestContinuousAtContinuousSpanEndsErrors(t *testing.T) {
	for _, s := range [][]SpanLoad[float64]{nil, {{0, math.NaN(), 0, -1}}, {{1, math.NaN(), 0, 0}}, {{1, 0, math.Inf(1), 0}}, {{1, 0, 0, 2}}} {
		_, err := ContinuousSpanEnds(s)
		var input *InvalidInputError
		if !errors.As(err, &input) || input.Name != "spans" {
			t.Fatal(err)
		}
	}
	s := []SpanLoad[float64]{{1, 0, 0, 0}}
	for _, c := range []struct {
		span    int
		x, e, i float64
		name    string
	}{{-1, 2, 0, 0, "span"}, {1, 2, 0, 0, "span"}, {0, 2, 0, 0, "x"}, {0, 0, 0, 0, "e"}, {0, 0, 1, 0, "i"}} {
		_, err := ContinuousAt(s, c.span, c.x, c.e, c.i)
		var input *InvalidInputError
		if !errors.As(err, &input) || input.Name != c.name {
			t.Fatal(c, err)
		}
	}
}

func part7Loads[T Float](v []T) []Load[T] {
	loads := make([]Load[T], fixtureSize(v[0]))
	for q := range loads {
		a := v[1+5*q : 6+5*q]
		switch fixtureSize(a[0]) {
		case 0:
			loads[q] = NewPointLoad(a[1], a[2])
		case 1:
			loads[q] = NewCoupleLoad(a[1], a[2])
		case 2:
			loads[q] = NewDistributedLoad(a[1], a[2], a[3], a[4])
		}
	}
	return loads
}

func part7LoadedReplay[T Float](t *testing.T) {
	path := "../tests/fixtures/" + fixtureFile[T]()
	at := 102
	if is32[T]() {
		at = 97
	}
	rowReplay(t, "loaded_beam", path, func(c []T) (Beam[T], error) { return LoadedBeamSimple(c[0], part7Loads(c[1:])) }, [4][2]int{{9, 9}, {11, 0}, {at, 4}, {}})
	at = 298
	if is32[T]() {
		at = 281
	}
	rowReplay(t, "loaded_beam_supports", path, func(c []T) (Beam[T], error) {
		return NewLoadedBeam(c[1], Supports(fixtureSize(c[0])), part7Loads(c[2:]))
	}, [4][2]int{{9, 9}, {33, 0}, {at, 4}, {}})
}

// Given load fixtures, when replayed on every support pair, then values and error tags meet the oracle.
func TestLoadedBeamReplay(t *testing.T) {
	part7LoadedReplay[float64](t)
	part7LoadedReplay[float32](t)
}

// Given Macaulay brackets, when evaluated before, at and after a load, then the right-side convention holds.
func TestLoadedBeamSingularityValues(t *testing.T) {
	for _, c := range []struct {
		x, a float64
		n    uint32
		want float64
	}{{1, 2, 0, 0}, {1, 2, 3, 0}, {2, 2, 0, 1}, {2, 2, 1, 0}, {3.5, 2, 0, 1}, {3.5, 2, 1, 1.5}, {math.NaN(), 2, 2, 0}} {
		if got := bracket(c.x, c.a, c.n); got != c.want {
			t.Fatal(c, got)
		}
	}
	if bracket(float32(4), float32(2), 3) != 8 {
		t.Fatal("float32 bracket")
	}
}

func part7Fields(t *testing.T, b Beam[float64]) [6][4]float64 {
	t.Helper()
	r, err := b.Reactions()
	if err != nil {
		t.Fatal(err)
	}
	out := [6][4]float64{{r.ForceA, r.ForceB, r.MomentA, r.MomentB}}
	for q, x := range []float64{0, 1, 2.5, 4, 6} {
		r, err := b.At(x, 3, 0.5)
		if err != nil {
			t.Fatal(err)
		}
		out[q+1] = [4]float64{r.Shear, r.Moment, r.Slope, r.Deflection}
	}
	return out
}

func part7Close(t *testing.T, a, b [6][4]float64) {
	t.Helper()
	for k := 0; k < 4; k++ {
		scale := 0.0
		for _, r := range b {
			scale = max(scale, math.Abs(r[k]))
		}
		for q := range a {
			if math.Abs(a[q][k]-b[q][k]) > 1e-12*scale {
				t.Fatal(q, k, a[q], b[q])
			}
		}
	}
}

// Given elementary or mixed loads, when combined, then closed forms, superposition, exact scaling and empty responses agree.
func TestLoadedBeamProperties(t *testing.T) {
	loads := []Load[float64]{NewPointLoad(2.0, 7), NewCoupleLoad(2.5, 4), NewDistributedLoad(1.0, 4, 2, 5)}
	combined, _ := LoadedBeamSimple(6, loads)
	var sum [6][4]float64
	for _, l := range loads {
		b, _ := LoadedBeamSimple(6, []Load[float64]{l})
		r := part7Fields(t, b)
		doubled := l
		doubled.P *= 2
		doubled.M *= 2
		doubled.W1 *= 2
		doubled.W2 *= 2
		d, _ := LoadedBeamSimple(6, []Load[float64]{doubled})
		want := part7Fields(t, d)
		for q := range r {
			for k, v := range r[q] {
				sum[q][k] += v
				if want[q][k] != 2*v {
					t.Fatal("scaling")
				}
			}
		}
	}
	part7Close(t, part7Fields(t, combined), sum)
	empty, _ := LoadedBeamSimple[float64](6, nil)
	part7Close(t, part7Fields(t, empty), [6][4]float64{})
	p, _ := NewSimplePoint(6.0, 2, 7)
	u, _ := NewSimpleUniform(6.0, 2.5)
	for q, load := range []Load[float64]{loads[0], NewDistributedLoad(0.0, 6, 2.5, 2.5)} {
		b, _ := LoadedBeamSimple(6, []Load[float64]{load})
		part7Close(t, part7Fields(t, b), part7Fields(t, []Beam[float64]{p, u}[q]))
	}
	b, _ := LoadedBeamSimple(6, loads[1:2])
	left, _ := b.At(math.Nextafter(2.5, 0), 3, 0.5)
	right, _ := b.At(2.5, 3, 0.5)
	if math.Abs(right.Moment-left.Moment-4) > 1e-12 {
		t.Fatal("couple jump")
	}
}

// Given couple and end moments, when evaluated, then derivatives, support deflections, end moments and jump agree.
func TestSimpleCoupleSimpleEndMomentsProperties(t *testing.T) {
	c, _ := NewSimpleCouple(8.0, 3, 7)
	e, _ := NewSimpleEndMoments(8.0, -2, 5)
	equal, _ := NewSimpleEndMoments(8.0, 5, 5)
	for _, b := range []Beam[float64]{c, e, equal} {
		for _, x := range []float64{0, 8} {
			r, _ := b.At(x, 3, 0.5)
			if r.Deflection != 0 {
				t.Fatal(r)
			}
		}
		h := b.Length() / 1024
		for _, x := range []float64{0.5, 2.5, 3.5, 5, 7.5} {
			lo, _ := b.At(x-h, 3, 0.5)
			hi, _ := b.At(x+h, 3, 0.5)
			mid, _ := b.At(x, 3, 0.5)
			if math.Abs((hi.Moment-lo.Moment)/(2*h)-mid.Shear) > 1e-5 {
				t.Fatal("dM/dx")
			}
		}
	}
	left, _ := e.At(0, 3, 0.5)
	right, _ := e.At(8, 3, 0.5)
	if left.Moment != -2 || right.Moment != 5 {
		t.Fatal("end moments")
	}
	lo, _ := c.At(math.Nextafter(3, 0), 3, 0.5)
	hi, _ := c.At(3, 3, 0.5)
	if math.Abs(hi.Moment-lo.Moment-7) > 1e-12 {
		t.Fatal("couple jump")
	}
}

// Given unequal continuous spans, when solved, then forces balance and moments, deflections and slopes match at supports.
func TestContinuousAtContinuousSpanEndsProperties(t *testing.T) {
	s := []SpanLoad[float64]{{3, 2, 4, 1}, {5, 1, 3, 4}, {4, 3, 2, 2.5}}
	ends, err := ContinuousSpanEnds(s)
	if err != nil {
		t.Fatal(err)
	}
	force, total := 0.0, 0.0
	for q, sp := range s {
		force += ends[q].ShearLeft - ends[q].ShearRight
		total += sp.W*sp.Length + sp.P
		lo, _ := ContinuousAt(s, q, 0, 3, 0.5)
		hi, _ := ContinuousAt(s, q, sp.Length, 3, 0.5)
		if lo.Deflection != 0 || hi.Deflection != 0 || math.Abs(lo.Moment-ends[q].MomentLeft) > 1e-12 || math.Abs(hi.Moment-ends[q].MomentRight) > 1e-12 {
			t.Fatal(q, lo, hi)
		}
		if q+1 < len(s) {
			next, _ := ContinuousAt(s, q+1, 0, 3, 0.5)
			if ends[q].MomentRight != ends[q+1].MomentLeft || math.Abs(hi.Slope-next.Slope) > 1e-12 {
				t.Fatal("continuity")
			}
		}
	}
	if math.Abs(force-total) > 1e-12*total {
		t.Fatal("equilibrium")
	}
	one, _ := ContinuousSpanEnds(s[:1])
	if one[0].MomentLeft != 0 || one[0].MomentRight != 0 {
		t.Fatal(one)
	}
	known, _ := ContinuousSpanEnds([]SpanLoad[float64]{{4, 3, 0, 0}, {4, 3, 0, 0}})
	if math.Abs(known[0].MomentRight+6) > 1e-12 {
		t.Fatal(known)
	}
}

func part7Scaling[T Float](t *testing.T) {
	c, _ := NewSimpleCouple(T(8), T(3), T(7))
	c2, _ := NewSimpleCouple(T(8), T(3), T(14))
	e, _ := NewSimpleEndMoments(T(8), T(-2), T(5))
	e2, _ := NewSimpleEndMoments(T(8), T(-4), T(10))
	for _, pair := range [][2]Beam[T]{{c, c2}, {e, e2}} {
		r, _ := pair[0].Reactions()
		s, _ := pair[1].Reactions()
		if s != (Reactions[T]{2 * r.ForceA, 2 * r.ForceB, 2 * r.MomentA, 2 * r.MomentB}) {
			t.Fatal("reaction scaling")
		}
		for _, x := range []T{0, 0.5, 2.5, 3, 3.5, 5, 8} {
			r, err := pair[0].At(x, 3, 0.5)
			s, err2 := pair[1].At(x, 3, 0.5)
			if err != nil || err2 != nil || s != (Response[T]{2 * r.Shear, 2 * r.Moment, 2 * r.Slope, 2 * r.Deflection}) {
				t.Fatal("response scaling", err, err2)
			}
		}
	}
}

// Given doubled moments, when evaluated in either precision, then reactions and responses double exactly.
func TestSimpleCoupleSimpleEndMomentsScaling(t *testing.T) {
	part7Scaling[float64](t)
	part7Scaling[float32](t)
}

// Given invalid loads and stiffness, when checked, then length precedes loads and x precedes e and i.
func TestLoadedBeamInputCheckOrder(t *testing.T) {
	loads := []Load[float64]{NewPointLoad(-1.0, math.NaN())}
	for _, c := range []struct {
		length float64
		name   string
	}{{0, "length"}, {6, "loads"}} {
		_, err := LoadedBeamSimple(c.length, loads)
		var input *InvalidInputError
		if !errors.As(err, &input) || input.Name != c.name {
			t.Fatal(err)
		}
	}
	b, _ := LoadedBeamSimple[float64](6, nil)
	for _, c := range []struct {
		x, e, i float64
		name    string
	}{{7, 0, 0, "x"}, {0, 0, 0, "e"}, {0, 1, 0, "i"}} {
		_, err := b.At(c.x, c.e, c.i)
		var input *InvalidInputError
		if !errors.As(err, &input) || input.Name != c.name {
			t.Fatal(err)
		}
	}
}
