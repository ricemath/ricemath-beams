package beams

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-beams-rust/go/internal/fixture"
)

// Given the manifests, when read, then the version and module contract agree.
func TestVersionAndModule(t *testing.T) {
	b, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(b), "\nversion = \""+Version+"\"\n") {
		t.Fatal("version differs from Cargo.toml")
	}
	b, err = os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(b) != "module github.com/ricemath/ricemath-beams-rust/go\n\ngo 1.24\n" {
		t.Fatal("module contract differs")
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum: %v", err)
	}
}

// Given each typed error, when wrapped, then Is, As and Display preserve its identity.
func TestErrors(t *testing.T) {
	input := &InvalidInputError{Name: "span", Reason: "x"}
	length := &LengthMismatchError{Name: "spacings", Expected: 2, Found: 1}
	value := &NoValueError{Reason: "r"}
	for i, tc := range []struct {
		err  error
		text string
	}{
		{input, "invalid input span: x"},
		{length, "slice spacings has length 1, needed is 2"},
		{value, "no value: r"},
	} {
		wrapped := fmt.Errorf("wrapped: %w", tc.err)
		if tc.err.Error() != tc.text {
			t.Fatal(tc.err)
		}
		for j, target := range []error{ErrInvalidInput, ErrLengthMismatch, ErrNoValue, errors.New("other")} {
			if errors.Is(wrapped, target) != (i == j) {
				t.Fatalf("Is(%v, %v)", wrapped, target)
			}
		}
	}
	var a *InvalidInputError
	var b *LengthMismatchError
	var c *NoValueError
	if !errors.As(fmt.Errorf("%w", input), &a) || a != input {
		t.Fatal("invalid input fields lost")
	}
	if !errors.As(fmt.Errorf("%w", length), &b) || b != length {
		t.Fatal("length fields lost")
	}
	if !errors.As(fmt.Errorf("%w", value), &c) || c != value {
		t.Fatal("no value fields lost")
	}
}

// Given generated fixtures, when read, then both precisions retain their rows and columns.
func TestFixtures(t *testing.T) {
	for _, tc := range []struct {
		name string
		rows int
	}{{"beams.tsv", 5489}, {"beams_f32.tsv", 5374}} {
		table, err := fixture.Read("../tests/fixtures/" + tc.name)
		if err != nil {
			t.Fatal(err)
		}
		want := strings.Fields("function what case args o scale k")
		if len(table.Rows) != tc.rows || !slices.Equal(table.Columns, want) {
			t.Fatalf("%s: rows=%d columns=%v", tc.name, len(table.Rows), table.Columns)
		}
		for i, name := range want {
			if table.Col(name) != i {
				t.Fatal(name)
			}
		}
		if table.Col("absent") != -1 {
			t.Fatal("absent column found")
		}
	}
}

// Given malformed or commented input, when read, then field counts and I/O errors are checked.
func TestReaderEdges(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, tc := range []struct {
		text string
		bad  bool
	}{
		{"# comment\na\tb\n1\n", true},
		{"a\n1\t2\n", true},
		{"# comment\na\tb\n# middle\n1\t2\n", false},
		{"# no header\n", true},
	} {
		if err := os.WriteFile(path, []byte(tc.text), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); (err != nil) != tc.bad {
			t.Fatalf("Read(%q): %v", tc.text, err)
		}
	}
	if _, err := fixture.Read(path + ".missing"); err == nil {
		t.Fatal("missing file accepted")
	}
}

// Given scalar and list fields, when parsed, then missing, nonfinite and invalid values stay distinct.
func TestFloat(t *testing.T) {
	for _, text := range []string{"nan", "inf", "-inf", "1.25"} {
		v, ok, err := fixture.Float(text)
		if err != nil || !ok {
			t.Fatalf("Float(%q): %v", text, err)
		}
		if (text == "nan" && !math.IsNaN(v)) || (text == "inf" && !math.IsInf(v, 1)) || (text == "-inf" && !math.IsInf(v, -1)) || (text == "1.25" && v != 1.25) {
			t.Fatal(text, v)
		}
	}
	if _, ok, err := fixture.Float("-"); err != nil || ok {
		t.Fatal("missing scalar")
	}
	if _, _, err := fixture.Float("invalid"); err == nil {
		t.Fatal("invalid scalar accepted")
	}
}

// Given list fields, when parsed, then absent and malformed lists remain distinct.
func TestFloats(t *testing.T) {
	values, err := fixture.Floats("1.25;2.5", ";")
	if err != nil || !slices.Equal(values, []float64{1.25, 2.5}) {
		t.Fatal(values, err)
	}
	if values, err := fixture.Floats("-", ","); err != nil || len(values) != 0 {
		t.Fatal(values, err)
	}
	for _, text := range []string{"invalid", "1,-", "1,"} {
		if _, err := fixture.Floats(text, ","); err == nil {
			t.Fatal("invalid list accepted", text)
		}
	}
}
