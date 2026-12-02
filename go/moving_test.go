package beams

import "testing"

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
		var m MovingMoment[T]
		var err error
		if at {
			ax, sp := fixtureTrain(c[2:])
			m, err = MovingMaxMomentAt(c[0], c[1], ax, sp)
		} else {
			ax, sp := fixtureTrain(c[1:])
			m, err = MovingMaxMoment(c[0], ax, sp)
		}
		return []T{m.Value, m.Section, m.Front}, err
	}
}
