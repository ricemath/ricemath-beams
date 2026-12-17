package beams

import (
	"math"
	"os"
	"slices"
	"strconv"
	"strings"
	"testing"
)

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
	n := func(i int) T { return stNum[T](t, f[i]) }
	switch f[0] {
	case "P":
		return NewPointLoad(n(1), n(2))
	case "C":
		return NewCoupleLoad(n(1), n(2))
	}
	return NewDistributedLoad(n(1), n(2), n(3), n(4))
}

func stParse[T Float](t *testing.T, f []string) (sup []NodeSupport, spans []StiffnessSpan[T]) {
	for _, ch := range f[2] {
		sup = append(sup, map[rune]NodeSupport{'F': NodeFree, 'P': NodePinned, 'X': NodeFixed}[ch])
	}
	for _, sp := range strings.Split(f[3], ";") {
		p := strings.Split(sp, ":")
		s := StiffnessSpan[T]{Length: stNum[T](t, p[0]), E: stNum[T](t, p[1]), I: stNum[T](t, p[2])}
		for _, l := range strings.Split(p[3], "|") {
			s.Loads = append(s.Loads, stLoad[T](t, l))
		}
		spans = append(spans, s)
	}
	return
}

func stReplay[T Float](t *testing.T, tol float64) {
	raw, err := os.ReadFile(repoPath(t, "tests/data/stiffness.tsv"))
	if err != nil {
		t.Fatal(err)
	}
	cases := map[string][]string{}
	rows := map[string][][]string{}
	scale := map[string]*[4]float64{}
	values := 0
	for _, line := range strings.Split(strings.TrimSpace(string(raw)), "\n") {
		f := strings.Split(line, "\t")
		switch f[0] {
		case "C":
			cases[f[1]] = f
		case "V":
			rows[f[1]] = append(rows[f[1]], f)
			if scale[f[1]] == nil {
				scale[f[1]] = new([4]float64)
			}
			for j := range scale[f[1]] {
				v, _ := strconv.ParseFloat(f[4+j], 64)
				scale[f[1]][j] = math.Max(scale[f[1]][j], math.Abs(v))
			}
		}
	}
	for name, def := range cases {
		sup, spans := stParse[T](t, def)
		for _, f := range rows[name] {
			k, _ := strconv.Atoi(f[2])
			r, err := StiffnessAt(spans, sup, k, stNum[T](t, f[3]))
			if err != nil {
				t.Fatal(name, err)
			}
			for j, g := range [4]T{r.Shear, r.Moment, r.Slope, r.Deflection} {
				want, _ := strconv.ParseFloat(f[4+j], 64)
				if math.Abs(float64(g)-want) > tol*scale[name][j] {
					t.Errorf("%s span %d x %s item %d: got %g want %g", name, k, f[3], j, g, want)
				}
			}
			values++
		}
	}
	if len(cases) != 6 || values != 75 {
		t.Fatalf("cases %d values %d", len(cases), values)
	}
}

// Given the mpmath values, when each case is solved, then all values agree as in the Rust test.
func TestStiffnessReplayF64(t *testing.T) { stReplay[float64](t, 1e-12) }
func TestStiffnessReplayF32(t *testing.T) { stReplay[float32](t, 2e-4) }

func stUniform(w float64) []Load[float64] { return []Load[float64]{NewDistributedLoad(0, 4, w, w)} }

func stPins(n int) []NodeSupport {
	return slices.Repeat([]NodeSupport{NodePinned}, n)
}

func TestStiffnessTwoEqualSpans(t *testing.T) {
	sp := StiffnessSpan[float64]{4, 1, 1, stUniform(3)}
	s, err := StiffnessSolve([]StiffnessSpan[float64]{sp, sp}, stPins(3))
	if err != nil {
		t.Fatal(err)
	}
	for i, g := range []float64{s[0].Ends.MomentB, s[1].Ends.MomentA, s[0].Ends.ForceA, s[0].Ends.ForceB + s[1].Ends.ForceA, s[1].Ends.ForceB} {
		if want := []float64{-6, -6, 4.5, 15, 4.5}[i]; math.Abs(g-want) > 1e-12 {
			t.Errorf("%g vs %g", g, want)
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
			if d := math.Max(math.Max(math.Abs(a.Shear-b.Shear), math.Abs(a.Moment-b.Moment)), math.Max(math.Abs(a.Slope-b.Slope), math.Abs(a.Deflection-b.Deflection))); d > 1e-11 {
				t.Errorf("span %d x %g differs by %g", k, x, d)
			}
		}
	}
}

func TestStiffnessErrorsInOrder(t *testing.T) {
	type S = StiffnessSpan[float64]
	ok, cf := S{4, 1, 1, nil}, []NodeSupport{NodeFixed, NodeFree}
	for _, c := range []struct {
		spans []S
		sup   []NodeSupport
		span  int
		x     float64
		want  string
	}{
		{nil, []NodeSupport{NodeFixed}, 0, 0, "InvalidInput:spans"},
		{[]S{{0, 1, 1, nil}}, cf, 0, 0, "InvalidInput:spans"},
		{[]S{{4, -1, 1, nil}}, cf, 0, 0, "InvalidInput:spans"},
		{[]S{{4, 1, math.NaN(), nil}}, cf, 0, 0, "InvalidInput:spans"},
		{[]S{{4, 1, 1, []Load[float64]{NewPointLoad(5.0, 1)}}}, cf, 0, 0, "InvalidInput:spans"},
		{[]S{ok}, []NodeSupport{NodeFixed}, 0, 0, "LengthMismatch:supports"},
		{[]S{ok}, []NodeSupport{NodeFree, NodeFree}, 0, 0, "InvalidInput:supports"},
		{[]S{ok}, []NodeSupport{NodePinned, NodeFree}, 0, 0, "InvalidInput:supports"},
		{[]S{ok}, stPins(2), 1, 0, "InvalidInput:span"},
		{[]S{ok}, stPins(2), 0, 4.5, "InvalidInput:x"},
	} {
		_, err := StiffnessAt(c.spans, c.sup, c.span, c.x)
		if err == nil || errTag(err) != c.want {
			t.Errorf("got %v, want %s", err, c.want)
		}
	}
}

func TestStiffnessOverflowGivesNoValue(t *testing.T) {
	sp := StiffnessSpan[float64]{4, 1, 1, stUniform(math.MaxFloat64)}
	_, err := StiffnessSolve([]StiffnessSpan[float64]{sp}, []NodeSupport{NodeFixed, NodeFree})
	if err == nil || !strings.HasPrefix(errTag(err), "NoValue") {
		t.Errorf("got %v", err)
	}
}
