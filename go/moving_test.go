package beams

import (
	"math"
	"testing"
)

// Given both scalar types, when moving fixtures replay, then all 78 rows match including errors.
func TestMovingMaxMomentReplay(t *testing.T) { movingReplays[float64](t); movingReplays[float32](t) }

func movingReplays[T Float](t *testing.T) {
	t.Helper()
	for _, at := range []bool{true, false} {
		name, n, e := "moving_max_moment", 25, 5
		if at {
			name, n, e = "moving_max_moment_at", 53, 8
		}
		r := replayFile(t, "../tests/fixtures/"+fixtureFile[T](), name, "value", movingShape[T](at))
		if r.rows != n || r.errors != e {
			t.Fatal(name, r)
		}
	}
}

func movingShape[T Float](at bool) func([]T, []T) ([]T, error) {
	return func(c, _ []T) ([]T, error) {
		start := 1
		if at {
			start = 2
		}
		ax, sp := fixtureTrain(c[start:])
		var m MovingMoment[T]
		var err error
		if at {
			m, err = MovingMaxMomentAt(c[0], c[1], ax, sp)
		} else {
			m, err = MovingMaxMoment(c[0], ax, sp)
		}
		return []T{m.Value, m.Section, m.Front}, err
	}
}

func trainMoment(t *testing.T, span, section, front float64) float64 {
	t.Helper()
	var m float64
	for k, p := range []float64{8, 32, 32} {
		x := front - float64(k)*14
		if x >= 0 && x <= span {
			v, err := InfluenceMoment(span, section, x)
			if err != nil {
				t.Fatal(err)
			}
			m = float64(p*v) + m
		}
	}
	return m
}

// Given a train, when its optimum is compared with front and section grids, then it is attained and bounds them.
func TestMovingMaxMomentProperties(t *testing.T) {
	ax, sp := []float64{8, 32, 32}, []float64{14, 14}
	for _, s := range []float64{15, 30, 36} {
		m, err := MovingMaxMomentAt(60, s, ax, sp)
		if err != nil {
			t.Fatal(err)
		}
		tol := 1e-12 * m.Value
		if math.Abs(m.Value-trainMoment(t, 60, s, m.Front)) > tol {
			t.Fatal("unattained", m)
		}
		for j := 0; j <= 2000; j++ {
			if trainMoment(t, 60, s, float64(j)*88/2000) > m.Value+tol {
				t.Fatal("front grid", m)
			}
		}
	}
	for _, l := range []float64{30, 60} {
		m, err := MovingMaxMoment(l, ax, sp)
		if err != nil {
			t.Fatal(err)
		}
		tol := 1e-12 * m.Value
		for j := 0; j <= 200; j++ {
			at, err := MovingMaxMomentAt(l, float64(j)*l/200, ax, sp)
			if err != nil || at.Value > m.Value+tol {
				t.Fatal("section grid", m, at, err)
			}
		}
		at, err := MovingMaxMomentAt(l, m.Section, ax, sp)
		if err != nil || math.Abs(at.Value-m.Value) > tol {
			t.Fatal("unattained", m, err)
		}
	}
}

// Given single, zero and tied trains, when maxima are found, then deterministic endpoints are retained.
func TestMovingMaxMomentSingleZeroTie(t *testing.T) {
	m, err := MovingMaxMoment(30.0, []float64{10}, nil)
	if err != nil || m != (MovingMoment[float64]{75, 15, 15}) {
		t.Fatal(m, err)
	}
	m, err = MovingMaxMoment(60.0, []float64{0, 0, 0}, []float64{14, 14})
	if err != nil || m != (MovingMoment[float64]{}) {
		t.Fatal(m, err)
	}
	for _, s := range []float64{0, 15, 30, 60} {
		at, err := MovingMaxMomentAt(60, s, []float64{0, 0, 0}, []float64{14, 14})
		if err != nil || at.Value != 0 || at.Front != s {
			t.Fatal(at, err)
		}
	}
	m, err = MovingMaxMoment(10.0, []float64{1, 1}, []float64{20})
	if err != nil || m != (MovingMoment[float64]{2.5, 5, 5}) {
		t.Fatal(m, err)
	}
}

// Given valid inputs whose arithmetic overflows, when evaluated, then nonfinite results return NoValue.
func TestMovingMaxMomentOverflow(t *testing.T) {
	for _, at := range []bool{false, true} {
		f := movingShape[float64](at)
		c := []float64{math.MaxFloat64, 1, 0, math.MaxFloat64}
		if at {
			c = []float64{math.MaxFloat64, math.MaxFloat64 / 2, 1, 0, math.MaxFloat64}
		}
		if _, err := f(c, nil); err == nil || errTag(err) != "NoValue" {
			t.Fatal(at, err)
		}
	}
	for _, f := range []func(float64, float64, float64, float64, float64) (float64, error){InfluenceDeflection[float64], InfluenceSlope[float64]} {
		if _, err := f(1e200, 5e199, 6e199, 1, 1); err == nil || errTag(err) != "NoValue" {
			t.Fatal(err)
		}
	}
}
