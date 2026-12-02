package beams

import (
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

func part7Loads[T Float](v []T) []Load[T] {
	loads := make([]Load[T], fixtureSize(v[0]))
	for q := range loads {
		a := v[1+5*q : 6+5*q]
		loads[q] = []Load[T]{NewPointLoad(a[1], a[2]), NewCoupleLoad(a[1], a[2]), NewDistributedLoad(a[1], a[2], a[3], a[4])}[fixtureSize(a[0])]
	}
	return loads
}

func part7BeamReplay[T Float](t *testing.T) {
	path := "../tests/fixtures/" + fixtureFile[T]()
	point, supports := 102, 298
	if is32[T]() {
		point, supports = 97, 281
	}
	rowReplay(t, "simple_couple", path, func(c []T) (Beam[T], error) { return NewSimpleCouple(c[0], c[1], c[2]) }, [4][2]int{{9, 9}, {18, 0}, {252, 9}, {}})
	rowReplay(t, "simple_end_moments", path, func(c []T) (Beam[T], error) { return NewSimpleEndMoments(c[0], c[1], c[2]) }, [4][2]int{{8, 8}, {20, 0}, {229, 9}, {}})
	rowReplay(t, "loaded_beam", path, func(c []T) (Beam[T], error) { return LoadedBeamSimple(c[0], part7Loads(c[1:])) }, [4][2]int{{9, 9}, {11, 0}, {point, 4}, {}})
	rowReplay(t, "loaded_beam_supports", path, func(c []T) (Beam[T], error) {
		return NewLoadedBeam(c[1], Supports(fixtureSize(c[0])), part7Loads(c[2:]))
	}, [4][2]int{{9, 9}, {33, 0}, {supports, 4}, {}})
}

// Given generated fixtures, when both precisions run, then values and typed error names match.
func TestSimpleCoupleSimpleEndMomentsLoadedBeamReplay(t *testing.T) {
	part7BeamReplay[float64](t)
	part7BeamReplay[float32](t)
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
