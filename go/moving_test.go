package beams

import (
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
		r := replayFile(t, "../tests/fixtures/"+fixtureFile[T](), name, movingShape[T](at))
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
