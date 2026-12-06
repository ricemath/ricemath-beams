package beams

import (
	"errors"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-beams-rust/go/internal/fixture"
)

type replayValue struct{ ctor, y []float64 }

type replayReport struct {
	rows, errors int
	maxErr       float64
	values       []replayValue
}

func errTag(err error) string {
	var in *InvalidInputError
	var ln *LengthMismatchError
	switch {
	case errors.As(err, &in):
		return "InvalidInput:" + in.Name
	case errors.As(err, &ln):
		return "LengthMismatch:" + ln.Name
	case errors.Is(err, ErrNoValue):
		return "NoValue"
	}
	return err.Error()
}

func parseList(t *testing.T, s string) []float64 {
	t.Helper()
	v, err := fixture.Floats(s, ",")
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func replayTolerance(t *testing.T, at, text string) float64 {
	t.Helper()
	k, ok, err := fixture.Float(text)
	if err != nil || !ok {
		t.Fatalf("%s: invalid tolerance %q: %v", at, text, err)
	}
	return k
}

func toT[T Float](v []float64) []T {
	out := make([]T, len(v))
	for i, x := range v {
		out[i] = fromF64[T](x)
	}
	return out
}

// replay runs the fixture rows of function and what through f and checks route O.
func replay[T Float](t *testing.T, function, what string, f func(ctor, call []T) ([]T, error)) replayReport {
	t.Helper()
	file := "beams.tsv"
	if is32[T]() {
		file = "beams_f32.tsv"
	}
	table, err := fixture.Read("../tests/fixtures/" + file)
	if err != nil {
		t.Fatal(err)
	}
	var rep replayReport
	var fails []string
	eps := toF64(epsilon[T]())
	for _, r := range table.Rows {
		if r[0] != function || r[1] != what {
			continue
		}
		rep.rows++
		ctorS, callS, _ := strings.Cut(r[3], ";")
		ctor, call := parseList(t, ctorS), parseList(t, callS)
		at := function + " " + what + " case " + r[2]
		res, err := f(toT[T](ctor), toT[T](call))
		if want, isErr := strings.CutPrefix(r[4], "err:"); isErr {
			rep.errors++
			if err == nil || errTag(err) != want {
				fails = append(fails, at+": expected err:"+want)
			}
			continue
		}
		o, scale := parseList(t, r[4]), parseList(t, r[5])
		k := replayTolerance(t, at, r[6])
		if err != nil || len(res) != len(o) || len(scale) != len(o) {
			fails = append(fails, at+": error or length mismatch")
			continue
		}
		y := make([]float64, len(res))
		for i, v := range res {
			y[i] = toF64(v)
			if !isFinite(v) {
				fails = append(fails, at+": nonfinite")
			} else if !math.IsInf(scale[i], 1) {
				d := math.Abs(y[i] - o[i])
				if scale[i] > 0 {
					rep.maxErr = max(rep.maxErr, d/(eps*scale[i]))
				}
				if d > k*eps*scale[i] {
					fails = append(fails, at+": route O bound exceeded")
				}
			}
		}
		rep.values = append(rep.values, replayValue{ctor, y})
	}
	if rep.rows == 0 {
		t.Fatalf("%s: no rows for %s %s", file, function, what)
	}
	if len(fails) > 0 {
		t.Fatalf("%s: %d failed rows:\n%s", file, len(fails), strings.Join(fails[:min(len(fails), 10)], "\n"))
	}
	t.Logf("%s %s %s: rows=%d errors=%d max O error=%.3g eps*scale", file, function, what, rep.rows, rep.errors, rep.maxErr)
	return rep
}

type beamReports struct{ new, reactions, at, extremes replayReport }

// replayBeam replays new, reactions, at and extremes rows of a closed-form beam type.
func replayBeam[T Float, B ClosedFormExtremes[T]](t *testing.T, function string, build func(c []T) (B, error)) beamReports {
	t.Helper()
	var r beamReports
	r.new = replay(t, function, "new", func(c, _ []T) ([]T, error) { _, err := build(c); return nil, err })
	r.reactions = replay(t, function, "reactions", func(c, _ []T) ([]T, error) {
		b, err := build(c)
		if err != nil {
			return nil, err
		}
		x, err := b.Reactions()
		return []T{x.ForceA, x.ForceB, x.MomentA, x.MomentB}, err
	})
	r.at = replay(t, function, "at", func(c, a []T) ([]T, error) {
		b, err := build(c)
		if err != nil {
			return nil, err
		}
		x, err := b.At(a[0], a[1], a[2])
		return []T{x.Shear, x.Moment, x.Slope, x.Deflection}, err
	})
	r.extremes = replay(t, function, "extremes", func(c, a []T) ([]T, error) {
		b, err := build(c)
		if err != nil {
			return nil, err
		}
		x, err := b.Extremes(a[0], a[1])
		return []T{x.Moment.Value, x.Moment.X, x.Deflection.Value, x.Deflection.X}, err
	})
	return r
}

// Given the factors of a force and a moment, when responses are formed, then they match the Rust test.
func TestLoadFactorsAndChecks(t *testing.T) {
	f := factorsFromForce(2.0, 4.0, 8.0, 0.5)
	m := factorsFromMoment(8.0, 4.0, 8.0, 0.5)
	want := factors[float64]{2, 8, 8, 32}
	if f != want || m != want {
		t.Fatal(f, m)
	}
	r, err := f.response(1, 0.5, 0.25, -0.125)
	if err != nil || r != (Response[float64]{2, 4, 2, -4}) {
		t.Fatal(r, err)
	}
	big := factorsFromForce[float32](1, 1e10, 1e15, 1e15)
	if !isFinite(big.deflection) || big.deflection <= 0.5 {
		t.Fatal("L^4 formed", big)
	}
	over := factorsFromForce[float32](1e30, 1e20, 1, 1)
	if _, err := over.response(1, 1, 1, 1); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
}

// Given non-finite fields, when checked, then ExtremesNoValue errors; finite values pass.
func TestExtremesNonFiniteResultsAreNoValue(t *testing.T) {
	r := Reactions[float64]{ForceA: 1, ForceB: math.Inf(1)}
	if _, err := r.checked(); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
	e := Extremes[float32]{Moment: Extreme[float32]{Value: 1}, Deflection: Extreme[float32]{Value: float32(math.NaN())}}
	if _, err := e.checked(); err == nil {
		t.Fatal("NaN accepted")
	}
	ok := Response[float64]{}
	if got, err := ok.checked(); err != nil || got != ok {
		t.Fatal(got, err)
	}
}

// Given inputs, when the Beam checks run, then reasons, names and order follow the Rust.
func TestBeamChecks(t *testing.T) {
	nan, inf := math.NaN(), math.Inf(1)
	for _, tc := range []struct {
		err  error
		want string
	}{
		{checkFinite("p", nan), "InvalidInput:p"},
		{checkFinite("p", -1.0), ""},
		{checkPositive("span", 0.0), "InvalidInput:span"},
		{checkPositive("span", inf), "InvalidInput:span"},
		{checkPositive("span", float32(1)), ""},
		{checkNonNegative("axles", 0.0), ""},
		{checkNonNegative("axles", -1.0), "InvalidInput:axles"},
		{checkPosition("a", 2.0, 2.0), ""},
		{checkPosition("a", 2.5, 2.0), "InvalidInput:a"},
		{checkPosition("a", float32(-0.1), 2), "InvalidInput:a"},
		{checkAt(1.0, 2.0, 0.0, 1.0), "InvalidInput:e"},
		{checkAt(1.0, 2.0, 1.0, nan), "InvalidInput:i"},
		{checkAt(3.0, 2.0, 0.0, 1.0), "InvalidInput:x"},
		{checkLen("spacings", []float64{1}, 2), "LengthMismatch:spacings"},
		{checkLen("spacings", []float64{1, 2}, 2), ""},
	} {
		if (tc.err == nil) != (tc.want == "") || (tc.err != nil && errTag(tc.err) != tc.want) {
			t.Errorf("got %v, want %q", tc.err, tc.want)
		}
	}
	if sqrt(4.0) != 2 || sqrt(float32(9)) != 3 || math.Signbit(abs(math.Copysign(0, -1))) || abs(float32(-2.5)) != 2.5 {
		t.Fatal("abs or sqrt")
	}
	if !is32[float32]() || is32[float64]() || epsilon[float32]() != 0x1p-23 || epsilon[float64]() != 0x1p-52 {
		t.Fatal("precision helpers")
	}
	if fromF64[float32](0.1) != float32(0.1) || toF64(float32(0.5)) != 0.5 || isFinite(float32(inf)) {
		t.Fatal("conversions")
	}
}

// Given the load and support values, when built, then the variants and names are kept.
func TestLoadConstructorsAndSupports(t *testing.T) {
	if l := NewPointLoad(1.0, 2.0); l.Kind != LoadPoint || l.A != 1 || l.P != 2 {
		t.Fatal(l)
	}
	if l := NewCoupleLoad(1.0, 2.0); l.Kind != LoadCouple || l.M != 2 {
		t.Fatal(l)
	}
	if l := NewDistributedLoad(1.0, 2.0, 3.0, 4.0); l.Kind != LoadDistributed || l.A2 != 2 || l.W2 != 4 {
		t.Fatal(l)
	}
	names := []string{"SimpleSimple", "FixedFree", "FixedFixed", "FixedSimple"}
	for i, n := range names {
		if Supports(i).String() != n {
			t.Fatal(i, n)
		}
	}
	if Supports(9).String() != "Supports(invalid)" {
		t.Fatal("invalid support name")
	}
}

// Given scalar results, when checked, then finite values survive and overflow returns NoValue.
func TestBeamScalarValue(t *testing.T) {
	if got, err := value(-0.5); err != nil || got != -0.5 {
		t.Fatal(got, err)
	}
	if _, err := value(float32(math.Inf(1))); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
}

// Given named float types and invalid inputs, when constructed, then precision and first errors are preserved.
func TestCantileverPointValidationOrder(t *testing.T) {
	type scalar32 float32
	if !is32[scalar32]() || !isNaN(fromF64[scalar32](math.NaN())) {
		t.Fatal("named float helpers")
	}
	for _, c := range [][3]float64{{0, -1, math.NaN()}, {1, -1, math.NaN()}, {1, 0, math.NaN()}} {
		_, err := NewCantileverPoint(c[0], c[1], c[2])
		name, reason := "p", "must be finite"
		if c[0] == 0 {
			name, reason = "length", "must be finite and greater than 0"
		} else if c[1] < 0 {
			name, reason = "a", "must be finite and inside the beam"
		}
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != name || invalid.Reason != reason {
			t.Fatalf("%v: %v", c, err)
		}
	}
}
