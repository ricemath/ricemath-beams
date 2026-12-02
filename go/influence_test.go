package beams

import (
	"math"
	"testing"
)

// Given both fixture tables, when influence functions run, then every oracle and error row agrees.
func TestInfluenceReplay(t *testing.T) {
	influenceReplays[float64](t)
	influenceReplays[float32](t)
}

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
		r := replayFile(t, path, tc.name, "value", tc.f)
		if r.rows != tc.rows || r.errors != tc.errors {
			t.Errorf("%s counts: %+v", tc.name, r)
		}
	}
}

// Given unit point loads, when influence ordinates are evaluated, then statics and reciprocity hold.
func TestInfluenceProperties(t *testing.T) {
	for _, row := range fixtureRows(t, "../tests/fixtures/beams.tsv", "influence_moment", "value") {
		if row.wantErr != "" {
			continue
		}
		l, s, x := row.ctor[0], row.ctor[1], row.ctor[2]
		a, ea := InfluenceReactionA(l, x)
		b, eb := InfluenceReactionB(l, x)
		if ea != nil || eb != nil || math.Abs(a+b-1) > 2*epsilon[float64]() {
			t.Fatal("reactions", row, ea, eb)
		}
		v, err := InfluenceShear(l, s, x)
		want := a
		if x <= s {
			want = -(x / l)
		}
		if err != nil || v != want {
			t.Fatal("shear", row, err)
		}
		m, err := InfluenceMoment(l, s, x)
		if err != nil {
			t.Fatal(err)
		}
		swapped, err := InfluenceMoment(l, x, s)
		if err != nil || math.Abs(m-swapped) > 4*epsilon[float64]()*l {
			t.Fatal("moment", row, err)
		}
	}
}

// Given elastic influence fixtures, when positions swap, then deflection satisfies Maxwell reciprocity.
func TestInfluenceDeflectionProperties(t *testing.T) {
	elasticProperties[float64](t)
	elasticProperties[float32](t)
}

func elasticProperties[T Float](t *testing.T) {
	t.Helper()
	path := "../tests/data/influence_deflection.tsv"
	if is32[T]() {
		path = "../tests/data/influence_deflection_f32.tsv"
	}
	for _, name := range []string{"influence_deflection", "influence_slope"} {
		for _, row := range fixtureRows(t, path, name, "value") {
			if row.wantErr != "" {
				continue
			}
			v := toT[T](row.ctor)
			f := InfluenceSlope[T]
			if name == "influence_deflection" {
				f = InfluenceDeflection[T]
			}
			y, err := f(v[0], v[1], v[2], v[3], v[4])
			if err != nil {
				t.Fatal(row, err, y)
			}
			if name == "influence_deflection" {
				swap, err := f(v[0], v[2], v[1], v[3], v[4])
				bound := row.k * float64(epsilon[T]()) * row.scale[0]
				if err != nil || math.Abs(float64(swap)-row.oracle[0]) > bound || math.Abs(float64(y)-float64(swap)) > 2*bound {
					t.Fatal("reciprocity", row, err)
				}
				if (v[1] == 0 || v[1] == v[0] || v[2] == 0 || v[2] == v[0]) && y != 0 {
					t.Fatal("support", row)
				}
			}
		}
	}
}

// Given unit-force beam fixture rows, when elastic influences run, then they meet the original component bounds.
func TestInfluenceDeflectionUnitRows(t *testing.T) {
	elasticUnitRows[float64](t)
	elasticUnitRows[float32](t)
}

func elasticUnitRows[T Float](t *testing.T) {
	t.Helper()
	count := 0
	for _, r := range fixtureRows(t, "../tests/fixtures/"+fixtureFile[T](), "simple_point", "at") {
		if r.wantErr != "" || math.Float64bits(r.ctor[2]) != math.Float64bits(1) {
			continue
		}
		count++
		c, a := toT[T](r.ctor), toT[T](r.call)
		for index, f := range map[int]func(T, T, T, T, T) (T, error){2: InfluenceSlope[T], 3: InfluenceDeflection[T]} {
			y, err := f(c[0], a[0], c[1], a[1], a[2])
			if err != nil || !isFinite(y) || math.Abs(float64(y)-r.oracle[index]) > r.k*float64(epsilon[T]())*r.scale[index] {
				t.Fatal(r, err, y)
			}
		}
	}
	if count == 0 {
		t.Fatal("no unit rows")
	}
}
