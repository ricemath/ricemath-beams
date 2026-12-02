package beams

import (
	"fmt"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-beams-rust/go/internal/fixture"
)

func fixtureFile[T Float]() string {
	if is32[T]() {
		return "beams_f32.tsv"
	}
	return "beams.tsv"
}

// fixtureSize accepts finite integer counts in [0,1e9], including negative zero.
func fixtureSize[T Float](v T) int {
	n := float64(v)
	if n < 0 || n > 1e9 || math.Trunc(n) != n || !isFinite(v) {
		panic("not a count")
	}
	return int(n)
}

// fixtureTrain decodes axle count, spacing count, axle loads, then spacings.
func fixtureTrain[T Float](v []T) ([]T, []T) {
	n, ns := fixtureSize(v[0]), fixtureSize(v[1])
	if len(v) != 2+n+ns {
		panic("moving load row: bad number of values")
	}
	return v[2 : 2+n], v[2+n:]
}

// fixtureCheck requires finite values even for infinite scales; zero scale is exact.
// The bound and worst-error units are k*eps*scale and abs(y-o)/(eps*scale).
func fixtureCheck[T Float](y []T, oracle, scale []float64, k float64) (string, float64) {
	if len(y) != len(oracle) || len(scale) != len(oracle) {
		return "value length mismatch", 0
	}
	var failures []string
	worst, eps := 0.0, float64(epsilon[T]())
	for i, v := range y {
		if !isFinite(v) {
			failures = append(failures, "nonfinite value")
			continue
		}
		if math.IsInf(scale[i], 0) {
			continue
		}
		d := math.Abs(float64(v) - oracle[i])
		if scale[i] > 0 {
			worst = max(worst, d/(eps*scale[i]))
		}
		if d > k*eps*scale[i] {
			failures = append(failures, fmt.Sprintf("value %d = %g vs %g (bound %g)", i, v, oracle[i], k*eps*scale[i]))
		}
	}
	return strings.Join(failures, "; "), worst
}

// replayFile uses the shared reader, parsers, error tags and report. All failures
// are collected in one Errorf; missing rows fail. No oracle tolerance is widened.
func replayFile[T Float](t *testing.T, path, function string, f func([]T, []T) ([]T, error)) replayReport {
	t.Helper()
	table, err := fixture.Read(path)
	if err != nil {
		t.Fatal(err)
	}
	if strings.Join(table.Columns, "\t") != "function\twhat\tcase\targs\to\tscale\tk" {
		t.Fatal("fixture columns", path)
	}
	var report replayReport
	var failures []string
	for _, r := range table.Rows {
		if r[0] != function || r[1] != "value" {
			continue
		}
		report.rows++
		c, a, ok := strings.Cut(r[3], ";")
		if !ok {
			t.Fatal("args without semicolon", r)
		}
		ctor := parseList(t, c)
		y, err := f(toT[T](ctor), toT[T](parseList(t, a)))
		failure := ""
		if want, ok := strings.CutPrefix(r[4], "err:"); ok {
			report.errors++
			if err == nil || errTag(err) != want {
				failure = fmt.Sprintf("expected err:%s, got %v", want, err)
			}
		} else if err != nil {
			failure = err.Error()
		} else {
			k, _, err := fixture.Float(r[6])
			if err != nil {
				t.Fatal(err)
			}
			var worst float64
			failure, worst = fixtureCheck(y, parseList(t, r[4]), parseList(t, r[5]), k)
			report.maxErr = max(report.maxErr, worst)
			values := make([]float64, len(y))
			for i, v := range y {
				values[i] = float64(v)
			}
			report.values = append(report.values, replayValue{ctor, values})
		}
		if failure != "" {
			failures = append(failures, function+" case "+r[2]+": "+failure)
		}
	}
	if report.rows == 0 {
		t.Fatal("no rows", path, function)
	}
	if len(failures) > 0 {
		t.Errorf("failed rows:\n%s", strings.Join(failures, "\n"))
	}
	t.Logf("%s %s: rows=%d errors=%d worst=%g eps*scale", path, function, report.rows, report.errors, report.maxErr)
	return report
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
