package beams

import "testing"

func portReplays[T Float](t *testing.T) {
	for _, tc := range []struct {
		name  string
		build func([]T) (Beam[T], error)
	}{
		{"simple_point", func(c []T) (Beam[T], error) { return NewSimplePoint(c[0], c[1], c[2]) }},
		{"simple_uniform", func(c []T) (Beam[T], error) { return NewSimpleUniform(c[0], c[1]) }},
		{"propped_point", func(c []T) (Beam[T], error) { return NewProppedPoint(c[0], c[1], c[2]) }},
		{"propped_uniform", func(c []T) (Beam[T], error) { return NewProppedUniform(c[0], c[1]) }},
		{"propped_partial_uniform", func(c []T) (Beam[T], error) { return NewProppedPartialUniform(c[0], c[1], c[2], c[3]) }},
	} {
		for _, what := range []string{"new", "reactions", "at", "extremes", "search"} {
			if (what == "extremes" && (tc.name == "propped_point" || tc.name == "propped_partial_uniform")) || (what == "search" && tc.name != "simple_point" && tc.name != "simple_uniform") {
				continue
			}
			operation := what
			if what == "search" {
				operation = "extremes"
			}
			path := "testdata/fixtures/" + fixtureFile[T]()
			if tc.name == "propped_partial_uniform" {
				path = repoPath(t, "tests/data/propped_partial_uniform.tsv")
				if is32[T]() {
					path = repoPath(t, "tests/data/propped_partial_uniform_f32.tsv")
				}
			}
			replayFile(t, path, tc.name, operation, func(c, a []T) ([]T, error) {
				b, err := tc.build(c)
				if err != nil || what == "new" {
					return nil, err
				}
				switch what {
				case "reactions":
					r, e := b.Reactions()
					return []T{r.ForceA, r.ForceB, r.MomentA, r.MomentB}, e
				case "at":
					r, e := b.At(a[0], a[1], a[2])
					return []T{r.Shear, r.Moment, r.Slope, r.Deflection}, e
				}
				var r Extremes[T]
				if what == "search" {
					r, err = SearchExtremes(b, a[0], a[1], nil)
				} else {
					closed, ok := b.(ClosedFormExtremes[T])
					if !ok {
						t.Fatalf("%s: beam does not implement ClosedFormExtremes", tc.name)
					}
					r, err = closed.Extremes(a[0], a[1])
				}
				return []T{r.Moment.Value, r.Moment.X, r.Deflection.Value, r.Deflection.X}, err
			})
		}
	}
}
