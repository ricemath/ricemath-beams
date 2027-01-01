package beams

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// Given the saved Rust results, when BeamCheck runs, then every saved field has the same bits.
func TestBeamCheckReplay(t *testing.T) {
	data, err := os.ReadFile("../tests/data/plain_api.txt")
	if os.IsNotExist(err) {
		t.Skip("repository replay data is absent")
	}
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for _, line := range strings.Split(string(data), "\n") {
		f := strings.Fields(line)
		if len(f) < 5 || f[0] != "bits" || !strings.HasPrefix(f[1], "beam_check::") || f[2] != "f64" {
			continue
		}
		k, err := strconv.Atoi(strings.TrimPrefix(f[3], "case="))
		if err != nil {
			t.Fatal(err)
		}
		n := float64(k)
		got, err := BeamCheck(10+n, 1, 0, 2.5+n, 2100+n, 3.25+n, 3+n)
		if err != nil {
			t.Fatal(err)
		}
		var values []float64
		switch f[1] {
		case "beam_check::reactions":
			values = []float64{got.Reactions.ForceA, got.Reactions.ForceB, got.Reactions.MomentA, got.Reactions.MomentB}
		case "beam_check::extremes":
			values = []float64{got.Extremes.Moment.Value, got.Extremes.Moment.X, got.Extremes.Deflection.Value, got.Extremes.Deflection.X}
		case "beam_check::stress":
			values = []float64{got.LargestShear, got.Stress}
		}
		for j, value := range values {
			want, err := strconv.ParseUint(f[4+j], 16, 64)
			if err != nil {
				t.Fatal(err)
			}
			if math.Float64bits(value) != want {
				t.Fatalf("%s field %d: %x != %x", line, j, math.Float64bits(value), want)
			}
		}
		count++
	}
	if count != 9 {
		t.Fatalf("replayed %d rows", count)
	}
}

// Given each supported case, when checked, then reactions and extremes equal the component calls.
func TestBeamCheckCases(t *testing.T) {
	for kind := 0; kind < 8; kind++ {
		got, err := BeamCheck[float64](6, kind, 2, 10, 2100, 3, 0.2)
		if err != nil {
			t.Fatal(kind, err)
		}
		beam, err := checkBeam[float64](6, kind, 2, 10)
		if err != nil {
			t.Fatal(err)
		}
		reactions, err := beam.Reactions()
		if err != nil {
			t.Fatal(err)
		}
		extremes, err := SearchExtremes(beam, 2100, 3, nil)
		if err != nil {
			t.Fatal(err)
		}
		if got.Reactions != reactions || math.Abs(got.Extremes.Moment.Value-extremes.Moment.Value) > 1e-6 || math.Abs(got.Extremes.Deflection.Value-extremes.Deflection.Value) > 1e-6 {
			t.Fatal(kind, got, extremes)
		}
		if !got.HasSpanRatio || got.SpanRatio != 6/math.Abs(got.Extremes.Deflection.Value) {
			t.Fatal(kind, got)
		}
		zero, err := BeamCheck[float64](6, kind, 2, 0, 2100, 3, 0.2)
		if err != nil || zero.HasSpanRatio || zero.Stress != 0 {
			t.Fatal(kind, zero, err)
		}
	}
}

// Given invalid or overflowing inputs, when checked, then the first invalid field or overflow is reported.
func TestBeamCheckErrors(t *testing.T) {
	for _, tc := range []struct {
		name                 string
		length               float64
		kind                 int
		a, load, e, i, fibre float64
	}{
		{"length", 0, 0, 2, 1, 0, 1, 1},
		{"a", 6, 0, 7, 1, 1, 1, 1},
		{"p", 6, 0, 2, math.Inf(1), 1, 1, 1},
		{"w", 6, 1, 0, math.Inf(1), 1, 1, 1},
		{"e", 6, 0, 2, 1, 0, 0, 0},
		{"i", 6, 0, 2, 1, 1, 0, 0},
		{"extreme_fibre", 6, 0, 2, 1, 1, 1, 0},
		{"case_kind", 6, 8, 2, 1, 1, 1, 1},
	} {
		_, err := BeamCheck(tc.length, tc.kind, tc.a, tc.load, tc.e, tc.i, tc.fibre)
		var bad *InvalidInputError
		if !errors.As(err, &bad) || bad.Name != tc.name {
			t.Fatal(tc.name, err)
		}
	}
	_, err := BeamCheck[float64](6, 1, 0, math.MaxFloat64, 1, 1, 1)
	if !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
}
