package beams

import (
	"bufio"
	"bytes"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

func referenceNumbers(t *testing.T, s string) []float64 {
	t.Helper()
	parts := strings.Split(s, ",")
	out := make([]float64, len(parts))
	for k, p := range parts {
		v, err := strconv.ParseFloat(p, 64)
		if err != nil {
			t.Fatal(err)
		}
		out[k] = v
	}
	return out
}

func TestUncertainReferenceCopy(t *testing.T) {
	original, err := os.ReadFile("../tests/data/uncertain_reference.tsv")
	if os.IsNotExist(err) {
		if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
			t.Fatal(err)
		}
		t.Skip("standalone module")
	}
	if err != nil {
		t.Fatal(err)
	}
	copied, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	if !bytes.Equal(original, copied) {
		t.Fatal("uncertainty reference copy differs")
	}
}

func TestUncertainReference(t *testing.T) {
	data, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	scanner := bufio.NewScanner(bytes.NewReader(data))
	count := 0
	for scanner.Scan() {
		line := scanner.Text()
		if strings.HasPrefix(line, "#") {
			continue
		}
		cols := strings.Split(line, "\t")
		t.Run(strconv.Itoa(count)+"/"+cols[0], func(t *testing.T) {
			v, u := referenceNumbers(t, cols[1]), referenceNumbers(t, cols[2])
			var corr [][]float64
			if cols[3] != "none" {
				flat := referenceNumbers(t, cols[3])
				corr = make([][]float64, len(v))
				for k := range corr {
					corr[k] = flat[k*len(v) : (k+1)*len(v)]
				}
			}
			r, plain, err := referenceUncertain(cols[0], v, u, corr)
			if err != nil {
				t.Fatal(err)
			}
			if r.Err != nil {
				t.Fatal(r.Err)
			}
			if math.Float64bits(r.Value) != math.Float64bits(plain) {
				t.Fatal("nominal bits differ")
			}
			gradient := referenceNumbers(t, cols[4])
			maxGradient := 0.0
			for _, g := range r.Gradient {
				maxGradient = math.Max(maxGradient, math.Abs(g))
			}
			floor := 1e-45
			if !strings.HasPrefix(cols[0], "influence_") {
				floor += 64 * 0x1p-52 * maxGradient
			}
			for k, g := range gradient {
				if math.Abs(r.Gradient[k]-g) > 1e-9*math.Abs(g)+floor {
					t.Fatalf("gradient %d: %.17g want %.17g", k, r.Gradient[k], g)
				}
			}
			expected, err := strconv.ParseFloat(cols[5], 64)
			if err != nil {
				t.Fatal(err)
			}
			if math.Abs(r.StdDev-expected) > 1e-9*math.Abs(expected)+1e-45 {
				t.Fatalf("std_dev %.17g want %.17g", r.StdDev, expected)
			}
		})
		count++
	}
	if err := scanner.Err(); err != nil {
		t.Fatal(err)
	}
	if count != 360 {
		t.Fatalf("replayed %d reference rows", count)
	}
}
