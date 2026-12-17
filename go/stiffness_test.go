package beams

import (
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

type stCase[T Float] struct {
	name     string
	supports []NodeSupport
	spans    []StiffnessSpan[T]
}

func stNum[T Float](t *testing.T, s string) T {
	t.Helper()
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		t.Fatal(err)
	}
	return fromF64[T](v)
}

func stLoad[T Float](t *testing.T, s string) Load[T] {
	f := strings.Split(s, ",")
	switch f[0] {
	case "P":
		return NewPointLoad(stNum[T](t, f[1]), stNum[T](t, f[2]))
	case "C":
		return NewCoupleLoad(stNum[T](t, f[1]), stNum[T](t, f[2]))
	}
	return NewDistributedLoad(stNum[T](t, f[1]), stNum[T](t, f[2]), stNum[T](t, f[3]), stNum[T](t, f[4]))
}

func stParse[T Float](t *testing.T, line string) stCase[T] {
	f := strings.Split(line, "\t")
	c := stCase[T]{name: f[1]}
	for _, ch := range f[2] {
		switch ch {
		case 'F':
			c.supports = append(c.supports, NodeFree)
		case 'P':
			c.supports = append(c.supports, NodePinned)
		default:
			c.supports = append(c.supports, NodeFixed)
		}
	}
	for _, sp := range strings.Split(f[3], ";") {
		p := strings.Split(sp, ":")
		s := StiffnessSpan[T]{Length: stNum[T](t, p[0]), E: stNum[T](t, p[1]), I: stNum[T](t, p[2])}
		for _, l := range strings.Split(p[3], "|") {
			s.Loads = append(s.Loads, stLoad[T](t, l))
		}
		c.spans = append(c.spans, s)
	}
	return c
}

func stReplay[T Float](t *testing.T, tol float64) {
	raw, err := os.ReadFile(repoPath(t, "tests/data/stiffness.tsv"))
	if err != nil {
		t.Fatal(err)
	}
	lines := strings.Split(strings.TrimSpace(string(raw)), "\n")
	cases, values := 0, 0
	for _, line := range lines {
		if !strings.HasPrefix(line, "C\t") {
			continue
		}
		c := stParse[T](t, line)
		cases++
		var rows [][]string
		var scale [4]float64
		for _, l := range lines {
			if f := strings.Split(l, "\t"); f[0] == "V" && f[1] == c.name {
				rows = append(rows, f)
				for j := range scale {
					v, _ := strconv.ParseFloat(f[4+j], 64)
					scale[j] = math.Max(scale[j], math.Abs(v))
				}
			}
		}
		for _, f := range rows {
			k, _ := strconv.Atoi(f[2])
			r, err := StiffnessAt(c.spans, c.supports, k, stNum[T](t, f[3]))
			if err != nil {
				t.Fatal(c.name, err)
			}
			got := [4]T{r.Shear, r.Moment, r.Slope, r.Deflection}
			for j := range got {
				want, _ := strconv.ParseFloat(f[4+j], 64)
				if math.Abs(float64(got[j])-want) > tol*scale[j] {
					t.Errorf("%s span %d x %s item %d: got %g want %g", c.name, k, f[3], j, got[j], want)
				}
			}
			values++
		}
	}
	if cases != 6 || values != 75 {
		t.Fatalf("cases %d values %d", cases, values)
	}
}

// Given the mpmath values, when each case is solved, then all values agree as in the Rust test.
func TestStiffnessReplayF64(t *testing.T) { stReplay[float64](t, 1e-12) }
func TestStiffnessReplayF32(t *testing.T) { stReplay[float32](t, 2e-4) }

func stUniform(w float64) []Load[float64] { return []Load[float64]{NewDistributedLoad(0, 4, w, w)} }

func stPins(n int) []NodeSupport {
	out := make([]NodeSupport, n)
	for i := range out {
		out[i] = NodePinned
	}
	return out
}

func TestStiffnessTwoEqualSpans(t *testing.T) {
	sp := StiffnessSpan[float64]{4, 1, 1, stUniform(3)}
	s, err := StiffnessSolve([]StiffnessSpan[float64]{sp, sp}, stPins(3))
	if err != nil {
		t.Fatal(err)
	}
	got := []float64{s[0].Ends.MomentB, s[1].Ends.MomentA, s[0].Ends.ForceA, s[0].Ends.ForceB + s[1].Ends.ForceA, s[1].Ends.ForceB}
	want := []float64{-6, -6, 4.5, 15, 4.5}
	for i := range got {
		if math.Abs(got[i]-want[i]) > 1e-12 {
			t.Errorf("%g vs %g", got[i], want[i])
		}
	}
}

func TestStiffnessAgreesWithThreeMoment(t *testing.T) {
	three := []SpanLoad[float64]{{4, 2, 5, 1}, {4, 1, 7, 3}}
	spans := make([]StiffnessSpan[float64], 0, len(three))
	for _, s := range three {
		spans = append(spans, StiffnessSpan[float64]{4, 1, 1, append(stUniform(s.W), NewPointLoad(s.A, s.P))})
	}
	for k := range spans {
		for _, x := range []float64{0, 0.9, 2, 3.5, 4} {
			a, err := StiffnessAt(spans, stPins(3), k, x)
			if err != nil {
				t.Fatal(err)
			}
			b, err := ContinuousAt(three, k, x, 1, 1)
			if err != nil {
				t.Fatal(err)
			}
			for _, d := range []float64{a.Shear - b.Shear, a.Moment - b.Moment, a.Slope - b.Slope, a.Deflection - b.Deflection} {
				if math.Abs(d) > 1e-11 {
					t.Errorf("span %d x %g differs by %g", k, x, d)
				}
			}
		}
	}
}

func TestStiffnessErrorsInOrder(t *testing.T) {
	ok := StiffnessSpan[float64]{4, 1, 1, nil}
	one := func(s StiffnessSpan[float64]) []StiffnessSpan[float64] { return []StiffnessSpan[float64]{s} }
	cf := []NodeSupport{NodeFixed, NodeFree}
	check := func(err error, want string) {
		t.Helper()
		if err == nil || errTag(err) != want {
			t.Errorf("got %v, want %s", err, want)
		}
	}
	_, err := StiffnessSolve[float64](nil, []NodeSupport{NodeFixed})
	check(err, "InvalidInput:spans")
	bad := []StiffnessSpan[float64]{{0, 1, 1, nil}, {4, -1, 1, nil}, {4, 1, math.NaN(), nil}, {4, 1, 1, []Load[float64]{NewPointLoad(5.0, 1)}}}
	for _, b := range bad {
		_, err = StiffnessSolve(one(b), cf)
		check(err, "InvalidInput:spans")
	}
	_, err = StiffnessSolve(one(ok), []NodeSupport{NodeFixed})
	check(err, "LengthMismatch:supports")
	for _, m := range [][]NodeSupport{{NodeFree, NodeFree}, {NodePinned, NodeFree}, {NodeFree, NodePinned}} {
		_, err = StiffnessSolve(one(ok), m)
		check(err, "InvalidInput:supports")
	}
	_, err = StiffnessAt(one(ok), stPins(2), 1, 0)
	check(err, "InvalidInput:span")
	_, err = StiffnessAt(one(ok), stPins(2), 0, 4.5)
	check(err, "InvalidInput:x")
}

func TestStiffnessOverflowGivesNoValue(t *testing.T) {
	sp := StiffnessSpan[float64]{4, 1, 1, stUniform(math.MaxFloat64)}
	_, err := StiffnessSolve([]StiffnessSpan[float64]{sp}, []NodeSupport{NodeFixed, NodeFree})
	if err == nil || !strings.HasPrefix(errTag(err), "NoValue") {
		t.Errorf("got %v", err)
	}
}
