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
	for _, path := range []string{"continuous", "influence", "moving", "search"} {
		b, err := os.ReadFile("../src/" + path + ".rs")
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
