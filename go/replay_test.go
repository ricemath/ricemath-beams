package beams

import (
	"fmt"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-beams-rust/go/internal/fixture"
)

type fixtureRow struct {
	function, what, caseID, wantErr string
	ctor, call, oracle, scale       []float64
	k                               float64
}

func fixtureFile[T Float]() string {
	if is32[T]() {
		return "beams_f32.tsv"
	}
	return "beams.tsv"
}

// fixtureRows reads and selects a function/what; missing rows and malformed columns fail.
func fixtureRows(t *testing.T, path, function, what string) []fixtureRow {
	t.Helper()
	table, err := fixture.Read(path)
	if err != nil {
		t.Fatal(err)
	}
	if strings.Join(table.Columns, "\t") != "function\twhat\tcase\targs\to\tscale\tk" {
		t.Fatal("fixture columns", path)
	}
	rows := make([]fixtureRow, 0)
	for _, v := range table.Rows {
		if v[0] != function || v[1] != what {
			continue
		}
		c, a, ok := strings.Cut(v[3], ";")
		if !ok {
			t.Fatal("args without semicolon", v)
		}
		r := fixtureRow{function: v[0], what: v[1], caseID: v[2], ctor: parseList(t, c), call: parseList(t, a), scale: parseList(t, v[5])}
		if want, ok := strings.CutPrefix(v[4], "err:"); ok {
			r.wantErr = want
		} else {
			r.oracle = parseList(t, v[4])
		}
		r.k, _, err = fixture.Float(v[6])
		if err != nil {
			t.Fatal(err)
		}
		rows = append(rows, r)
	}
	if len(rows) == 0 {
		t.Fatalf("%s: no rows for %s %s", path, function, what)
	}
	return rows
}

// fixtureSize accepts finite integer counts in [0,1e9], including negative zero.
func fixtureSize[T Float](v T) int {
	n := float64(v)
	if n < 0 || n > 1e9 || math.Trunc(n) != n || !isFinite(v) {
		panic("not a count")
	}
	return int(n)
}

// fixtureLoads decodes count then kind and four fields; the length must match exactly.
func fixtureLoads[T Float](v []T) []Load[T] {
	n := fixtureSize(v[0])
	if len(v) != 1+5*n {
		panic("engine row: bad number of values")
	}
	out := make([]Load[T], n)
	for q := range n {
		l := v[1+5*q : 6+5*q]
		switch fixtureSize(l[0]) {
		case 0:
			out[q] = NewPointLoad(l[1], l[2])
		case 1:
			out[q] = NewCoupleLoad(l[1], l[2])
		case 2:
			out[q] = NewDistributedLoad(l[1], l[2], l[3], l[4])
		default:
			panic("engine row: load kind")
		}
	}
	return out
}

// fixtureSupports maps codes 0..3 to the four pairs in Rust fixture order.
func fixtureSupports(code float64) Supports {
	n := fixtureSize(code)
	if n > 3 {
		panic("support code")
	}
	return Supports(n)
}

// fixtureTrain decodes axle count, spacing count, axle loads, then spacings.
func fixtureTrain[T Float](v []T) ([]T, []T) {
	n, ns := fixtureSize(v[0]), fixtureSize(v[1])
	if len(v) != 2+n+ns {
		panic("moving load row: bad number of values")
	}
	return v[2 : 2+n], v[2+n:]
}

// fixtureSpans decodes N and N groups of length,w,p,a; remaining values are call inputs.
func fixtureSpans[T Float](v []T) ([]SpanLoad[T], []T) {
	n := fixtureSize(v[0])
	if len(v) <= 4*n {
		panic("continuous beam row: bad number of values")
	}
	out := make([]SpanLoad[T], n)
	for q := range n {
		a := v[1+4*q : 5+4*q]
		out[q] = SpanLoad[T]{a[0], a[1], a[2], a[3]}
	}
	return out, v[1+4*n:]
}

// checkFixtureRow requires finite values even for infinite scales; zero scale is exact.
// Its bound and worst-error units are exactly k*eps*scale and abs(y-o)/(eps*scale).
func checkFixtureRow[T Float](r fixtureRow, y []T, err error) ([]string, float64) {
	at := fmt.Sprintf("%s %s case %s %v %v", r.function, r.what, r.caseID, r.ctor, r.call)
	if r.wantErr != "" {
		if err == nil || errTag(err) != r.wantErr {
			return []string{fmt.Sprintf("%s: expected err:%s, got %v", at, r.wantErr, err)}, 0
		}
		return nil, 0
	}
	if err != nil || len(y) != len(r.oracle) || len(r.scale) != len(r.oracle) {
		return []string{fmt.Sprintf("%s: error %v or value length mismatch", at, err)}, 0
	}
	fails := make([]string, 0)
	worst := 0.0
	eps := float64(epsilon[T]())
	for i, v := range y {
		if !isFinite(v) {
			fails = append(fails, fmt.Sprintf("%s: nonfinite value %d", at, i))
			continue
		}
		s := r.scale[i]
		if math.IsInf(s, 0) {
			continue
		}
		d := math.Abs(float64(v) - r.oracle[i])
		if s > 0 {
			worst = max(worst, d/(eps*s))
		}
		if d > r.k*eps*s {
			fails = append(fails, fmt.Sprintf("%s: O value %d = %g vs %g (bound %g)", at, i, v, r.oracle[i], r.k*eps*s))
		}
	}
	return fails, worst
}

func replayFailure(fails []string) string { return "failed rows:\n" + strings.Join(fails, "\n") }

// replayFile accumulates every failure in one Errorf and returns counts, errors and worst error.
func replayFile[T Float](t *testing.T, path, function, what string, f func([]T, []T) ([]T, error)) replayReport {
	t.Helper()
	var report replayReport
	fails := make([]string, 0)
	for _, r := range fixtureRows(t, path, function, what) {
		report.rows++
		if r.wantErr != "" {
			report.errors++
		}
		y, err := f(toT[T](r.ctor), toT[T](r.call))
		bad, worst := checkFixtureRow(r, y, err)
		fails = append(fails, bad...)
		report.maxErr = max(report.maxErr, worst)
		if err == nil && r.wantErr == "" {
			report.values = append(report.values, replayValue{r.ctor, toT[float64](toFloat64(y))})
		}
	}
	if len(fails) > 0 {
		t.Errorf("%s", replayFailure(fails))
	}
	t.Logf("%s %s %s: rows=%d errors=%d worst=%g eps*scale", path, function, what, report.rows, report.errors, report.maxErr)
	return report
}

func toFloat64[T Float](v []T) []float64 {
	out := make([]float64, len(v))
	for i, x := range v {
		out[i] = float64(x)
	}
	return out
}

func scalar2[T Float](f func(T, T) (T, error)) func([]T, []T) ([]T, error) {
	return func(c, _ []T) ([]T, error) { v, err := f(c[0], c[1]); return []T{v}, err }
}

func scalar3[T Float](f func(T, T, T) (T, error)) func([]T, []T) ([]T, error) {
	return func(c, _ []T) ([]T, error) { v, err := f(c[0], c[1], c[2]); return []T{v}, err }
}

func scalar5[T Float](f func(T, T, T, T, T) (T, error)) func([]T, []T) ([]T, error) {
	return func(c, _ []T) ([]T, error) { v, err := f(c[0], c[1], c[2], c[3], c[4]); return []T{v}, err }
}

// replayBeamRows covers any Beam constructor without requiring closed-form extremes.
func replayBeamRows[T Float, B Beam[T]](t *testing.T, name string, makeBeam func([]T) (B, error)) [3]replayReport {
	t.Helper()
	path := "../tests/fixtures/" + fixtureFile[T]()
	return [3]replayReport{
		replayFile(t, path, name, "new", func(c, _ []T) ([]T, error) { _, err := makeBeam(c); return nil, err }),
		replayFile(t, path, name, "reactions", func(c, _ []T) ([]T, error) {
			b, err := makeBeam(c)
			if err != nil {
				return nil, err
			}
			r, err := b.Reactions()
			return []T{r.ForceA, r.ForceB, r.MomentA, r.MomentB}, err
		}),
		replayFile(t, path, name, "at", func(c, a []T) ([]T, error) {
			b, err := makeBeam(c)
			if err != nil {
				return nil, err
			}
			r, err := b.At(a[0], a[1], a[2])
			return []T{r.Shear, r.Moment, r.Slope, r.Deflection}, err
		}),
	}
}

func replayExtremeRows[T Float, B Beam[T]](t *testing.T, name string, makeBeam func([]T) (B, error), ext func(B, T, T) (Extremes[T], error)) replayReport {
	t.Helper()
	return replayFile(t, "../tests/fixtures/"+fixtureFile[T](), name, "extremes", func(c, a []T) ([]T, error) {
		b, err := makeBeam(c)
		if err != nil {
			return nil, err
		}
		r, err := ext(b, a[0], a[1])
		return []T{r.Moment.Value, r.Moment.X, r.Deflection.Value, r.Deflection.X}, err
	})
}

// Given actual oracle rows, when a result is perturbed, then both mutations fail with the required prefix.
func TestReplayRejectsPerturbation(t *testing.T) {
	rows := fixtureRows(t, "../tests/fixtures/beams.tsv", "influence_reaction_a", "value")
	for _, factor := range []float64{1 + 1e-6, 1 + 0x1p-40} {
		failures := make([]string, 0)
		for _, r := range rows {
			if r.wantErr != "" {
				continue
			}
			v, err := InfluenceReactionA(r.ctor[0], r.ctor[1])
			bad, _ := checkFixtureRow(r, []float64{v * factor}, err)
			failures = append(failures, bad...)
		}
		if len(failures) == 0 || !strings.HasPrefix(replayFailure(failures), "failed rows") {
			t.Fatal("mutation accepted", factor)
		}
	}
}
