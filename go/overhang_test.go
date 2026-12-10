package beams

import "testing"

func rowReplay[T Float](t *testing.T, name, path string, build func([]T) (Beam[T], error), counts [4][2]int) {
	t.Helper()
	for j, what := range []string{"new", "reactions", "at", "extremes"} {
		if counts[j][0] == 0 {
			continue
		}
		report := replayFile(t, path, name, what, func(c, a []T) ([]T, error) {
			b, err := build(c)
			if err != nil || what == "new" {
				return nil, err
			}
			switch what {
			case "reactions":
				r, err := b.Reactions()
				return []T{r.ForceA, r.ForceB, r.MomentA, r.MomentB}, err
			case "at":
				r, err := b.At(a[0], a[1], a[2])
				return []T{r.Shear, r.Moment, r.Slope, r.Deflection}, err
			default:
				closed, ok := b.(ClosedFormExtremes[T])
				if !ok {
					t.Fatalf("%s: beam does not implement ClosedFormExtremes", name)
				}
				r, err := closed.Extremes(a[0], a[1])
				return []T{r.Moment.Value, r.Moment.X, r.Deflection.Value, r.Deflection.X}, err
			}
		})
		if report.rows != counts[j][0] || report.errors != counts[j][1] {
			t.Fatalf("%s %s counts: %+v", name, what, report)
		}
	}
}

func overhangReplays[T Float](t *testing.T) {
	at := 222
	if is32[T]() {
		at = 219
	}
	path := "testdata/fixtures/" + fixtureFile[T]()
	rowReplay(t, "overhang_point", path, func(c []T) (Beam[T], error) { return NewOverhangPoint(c[0], c[1], c[2]) }, [4][2]int{{10, 10}, {16, 0}, {at, 9}, {18, 2}})
	rowReplay(t, "overhang_uniform", path, func(c []T) (Beam[T], error) { return NewOverhangUniform(c[0], c[1], c[2]) }, [4][2]int{{10, 10}, {16, 0}, {at, 9}, {}})
	suffix := ".tsv"
	if is32[T]() {
		suffix = "_f32.tsv"
	}
	rowReplay(t, "overhang_both_uniform", repoPath(t, "tests/data/overhang_both_uniform"+suffix), func(c []T) (Beam[T], error) { return NewOverhangBothUniform(c[0], c[1], c[2], c[3]) }, [4][2]int{{4, 4}, {8, 1}, {11, 4}, {}})
	rowReplay(t, "overhang_both_point", repoPath(t, "tests/data/overhang_both_point"+suffix), func(c []T) (Beam[T], error) { return NewOverhangBothPoint(c[0], c[1], c[2], c[3], c[4]) }, [4][2]int{{5, 5}, {9, 1}, {12, 4}, {}})
}

// Given generated fixtures, when all four overhang types run, then oracle values and errors match.
func TestOverhangPointOverhangUniformOverhangBothUniformOverhangBothPointReplay(t *testing.T) {
	overhangReplays[float64](t)
	overhangReplays[float32](t)
}
