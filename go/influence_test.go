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
		{"influence_reaction_a", 23, 5, func(c, _ []T) ([]T, error) { v, e := InfluenceReactionA(c[0], c[1]); return []T{v}, e }},
		{"influence_reaction_b", 23, 5, func(c, _ []T) ([]T, error) { v, e := InfluenceReactionB(c[0], c[1]); return []T{v}, e }},
		{"influence_shear", 72, 6, func(c, _ []T) ([]T, error) { v, e := InfluenceShear(c[0], c[1], c[2]); return []T{v}, e }},
		{"influence_moment", 72, 6, func(c, _ []T) ([]T, error) { v, e := InfluenceMoment(c[0], c[1], c[2]); return []T{v}, e }},
		{"influence_deflection", 14, 6, func(c, _ []T) ([]T, error) {
			v, e := InfluenceDeflection(c[0], c[1], c[2], c[3], c[4])
			return []T{v}, e
		}},
		{"influence_slope", 14, 6, func(c, _ []T) ([]T, error) { v, e := InfluenceSlope(c[0], c[1], c[2], c[3], c[4]); return []T{v}, e }},
	} {
		path := "testdata/fixtures/" + fixtureFile[T]()
		if tc.rows == 14 {
			path = repoPath(t, "tests/data/influence_deflection.tsv")
			if is32[T]() {
				path = repoPath(t, "tests/data/influence_deflection_f32.tsv")
			}
		}
		r := replayFile(t, path, tc.name, "value", tc.f)
		if r.rows != tc.rows || r.errors != tc.errors {
			t.Errorf("%s counts: %+v", tc.name, r)
		}
	}
}
