package beams

import "testing"

// Given both scalar types, when influence fixtures replay, then values and error tags agree.
func TestInfluenceReplay(t *testing.T) { influenceReplays[float64](t); influenceReplays[float32](t) }

func influenceReplays[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		name         string
		rows, errors int
		f            func([]T, []T) ([]T, error)
	}{
		{"influence_reaction_a", 23, 5, scalar2(InfluenceReactionA[T])},
		{"influence_reaction_b", 23, 5, scalar2(InfluenceReactionB[T])},
		{"influence_shear", 72, 6, scalar3(InfluenceShear[T])},
		{"influence_moment", 72, 6, scalar3(InfluenceMoment[T])},
		{"influence_deflection", 14, 6, scalar5(InfluenceDeflection[T])},
		{"influence_slope", 14, 6, scalar5(InfluenceSlope[T])},
	} {
		path := "../tests/fixtures/" + fixtureFile[T]()
		if tc.rows == 14 {
			path = "../tests/data/influence_deflection.tsv"
			if is32[T]() {
				path = "../tests/data/influence_deflection_f32.tsv"
			}
		}
		r := replayFile(t, path, tc.name, tc.f)
		if r.rows != tc.rows || r.errors != tc.errors {
			t.Errorf("%s counts: %+v", tc.name, r)
		}
	}
}
