package beams

import (
	"io/fs"
	"math"
	"regexp"
	"strings"
	"testing"
)

func part7Spans[T Float](c []T) (loads []SpanLoad[T], rest []T) {
	spans := make([]SpanLoad[T], fixtureSize(c[0]))
	for q := range spans {
		spans[q] = SpanLoad[T]{c[1+4*q], c[2+4*q], c[3+4*q], c[4+4*q]}
	}
	return spans, c[1+4*len(spans):]
}

func part7ContinuousReplay[T Float](t *testing.T) {
	fixture, extremes := "testdata/fixtures/"+fixtureFile[T](), repoPath(t, "tests/data/continuous_extremes"+strings.TrimPrefix(fixtureFile[T](), "beams"))
	for _, tc := range [][3]string{{"continuous_span_ends", "value", fixture}, {"continuous_at", "value", fixture}, {"continuous_extremes", "uniform", extremes}, {"continuous_extremes", "point", extremes}, {"continuous_extremes", "uplift", extremes}, {"continuous_extremes", "error", extremes}} {
		replayFile(t, tc[2], tc[0], tc[1], func(c, a []T) ([]T, error) {
			s, tail := part7Spans(c)
			var out []T
			switch tc[0] {
			case "continuous_at":
				r, err := ContinuousAt(s, fixtureSize(tail[0]), tail[1], tail[2], tail[3])
				return []T{r.Shear, r.Moment, r.Slope, r.Deflection}, err
			case "continuous_span_ends":
				r, err := ContinuousSpanEnds(s)
				for _, x := range r {
					out = append(out, x.MomentLeft, x.MomentRight, x.ShearLeft, x.ShearRight)
				}
				return out, err
			default:
				r, err := ContinuousExtremes(s, a[0], a[1])
				for _, x := range r {
					out = append(out, x.Moment.Value, x.Moment.X, x.Deflection.Value, x.Deflection.X)
				}
				return out, err
			}
		})
	}
}

// Given generated fixtures, when both precisions run, then all 127 continuous and 80 extremes rows match, including errors.As input names.
func TestContinuousSpanEndsContinuousAtContinuousExtremesReplay(t *testing.T) {
	part7ContinuousReplay[float64](t)
	part7ContinuousReplay[float32](t)
}

// Given Rust public free functions, when compared to the Go map, then their sets match exactly.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{"influence_reaction_a": InfluenceReactionA[float64], "influence_reaction_b": InfluenceReactionB[float64], "influence_deflection": InfluenceDeflection[float64], "influence_slope": InfluenceSlope[float64], "influence_shear": InfluenceShear[float64], "influence_moment": InfluenceMoment[float64], "moving_max_moment_at": MovingMaxMomentAt[float64], "moving_max_moment": MovingMaxMoment[float64], "search_extremes": SearchExtremes[float64], "continuous_span_ends": ContinuousSpanEnds[float64], "continuous_at": ContinuousAt[float64], "continuous_extremes": ContinuousExtremes[float64]}
	for _, path := range []string{"continuous", "influence", "moving", "search"} {
		b, err := fs.ReadFile(repoDir(t, "src"), path+".rs")
		if err != nil {
			t.Fatal(err)
		}
		for _, m := range regexp.MustCompile(`(?m)^pub fn ([a-z_]+)`).FindAllStringSubmatch(strings.SplitN(string(b), "#[cfg(test)]", 2)[0], -1) {
			// The inventory checks the plain API only; Go uncertainty support is handled separately.
			if strings.HasSuffix(m[1], "_u") || strings.HasSuffix(m[1], "_propagate") {
				continue
			}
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
	path := "testdata/fixtures/" + fixtureFile[T]()
	counts := map[bool][2]int{false: {102, 298}, true: {97, 281}}[is32[T]()]
	rowReplay(t, "simple_couple", path, func(c []T) (Beam[T], error) { return NewSimpleCouple(c[0], c[1], c[2]) }, [4][2]int{{9, 9}, {18, 0}, {252, 9}, {}})
	rowReplay(t, "simple_end_moments", path, func(c []T) (Beam[T], error) { return NewSimpleEndMoments(c[0], c[1], c[2]) }, [4][2]int{{8, 8}, {20, 0}, {229, 9}, {}})
	rowReplay(t, "loaded_beam", path, func(c []T) (Beam[T], error) { return LoadedBeamSimple(c[0], part7Loads(c[1:])) }, [4][2]int{{9, 9}, {11, 0}, {counts[0], 4}, {}})
	rowReplay(t, "loaded_beam_supports", path, func(c []T) (Beam[T], error) {
		return NewLoadedBeam(c[1], Supports(fixtureSize(c[0])), part7Loads(c[2:]))
	}, [4][2]int{{9, 9}, {33, 0}, {counts[1], 4}, {}})
}

func TestSimpleCoupleSimpleEndMomentsLoadedBeamReplay(t *testing.T) {
	part7BeamReplay[float64](t)
	part7BeamReplay[float32](t)
}

func TestLoadedBeamSingularityValues(t *testing.T) {
	for _, c := range [][3]float64{{1, 0, 0}, {1, 3, 0}, {2, 0, 1}, {2, 1, 0}, {3.5, 0, 1}, {3.5, 1, 1.5}, {math.NaN(), 2, 0}, {4, 3, 8}} {
		if bracket(c[0], 2, uint32(c[1])) != c[2] || bracket(float32(c[0]), 2, uint32(c[1])) != float32(c[2]) {
			t.Fatal(c)
		}
	}
}

func part7Tag[T any](_ T, e error) string { return errTag(e) }
func TestLoadedBeamInputCheckOrder(t *testing.T) {
	loads := []Load[float64]{NewPointLoad(-1.0, math.NaN())}
	b, err := LoadedBeamSimple[float64](6, nil)
	if err != nil {
		t.Fatal(err)
	}
	for _, c := range [][2]string{{part7Tag(LoadedBeamSimple(0, loads)), "InvalidInput:length"}, {part7Tag(LoadedBeamSimple(6, loads)), "InvalidInput:loads"}, {part7Tag(b.At(7, 0, 0)), "InvalidInput:x"}, {part7Tag(b.At(0, 0, 0)), "InvalidInput:e"}, {part7Tag(b.At(0, 1, 0)), "InvalidInput:i"}} {
		if c[0] != c[1] {
			t.Fatal(c)
		}
	}
}
