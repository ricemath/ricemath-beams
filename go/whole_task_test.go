package beams

import (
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
