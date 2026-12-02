package beams

import "math"

// Helpers for the Rust Float trait. abs and sqrt give the libm bits: math.Abs is exact and
// math.Sqrt is correctly rounded, and for float32 the float64 root rounded once to float32
// is the correctly rounded float32 root. toF64 is exact. fromF64 is the nearest value, as
// in Rust. Go uses math.Sqrt rather than Rust's libm implementation; float32 inputs
// are evaluated in float64 and rounded back. Results agree within fixture tolerances.

func is32[T Float]() bool {
	v := 1 + 0x1p-30
	return float64(T(v)) == 1
}

func epsilon[T Float]() T {
	if is32[T]() {
		return fromF64[T](0x1p-23)
	}
	return fromF64[T](0x1p-52)
}

func fromF64[T Float](v float64) T { return T(v) }

func toF64[T Float](x T) float64 { return float64(x) }

func abs[T Float](x T) T { return T(math.Abs(float64(x))) }

func sqrt[T Float](x T) T { return T(math.Sqrt(float64(x))) }

func isNaN[T Float](x T) bool { return math.IsNaN(float64(x)) }

func isFinite[T Float](x T) bool {
	f := float64(x)
	return !isNaN(x) && !math.IsInf(f, 0)
}

func invalid(name, reason string) error { return &InvalidInputError{Name: name, Reason: reason} }

// checkFinite is rule I1: v is finite.
func checkFinite[T Float](name string, v T) error {
	if isFinite(v) {
		return nil
	}
	return invalid(name, "must be finite")
}

// checkPositive is rules I2 and I4: v is finite and greater than 0.
func checkPositive[T Float](name string, v T) error {
	if isFinite(v) && v > 0 {
		return nil
	}
	return invalid(name, "must be finite and greater than 0")
}

// checkNonNegative is rule I5: v is finite and at least 0.
func checkNonNegative[T Float](name string, v T) error {
	if isFinite(v) && v >= 0 {
		return nil
	}
	return invalid(name, "must be finite and at least 0")
}

// checkPosition is rule I3: v is finite and 0 <= v <= length.
func checkPosition[T Float](name string, v, length T) error {
	if isFinite(v) && v >= 0 && v <= length {
		return nil
	}
	return invalid(name, "must be finite and inside the beam")
}

// checkAt is rule I4 for At: x inside the beam, then e and i.
func checkAt[T Float](x, length, e, i T) error {
	if err := checkPosition("x", x, length); err != nil {
		return err
	}
	return checkStiffness(e, i)
}

// checkStiffness is rule I4: e and i are finite and greater than 0.
func checkStiffness[T Float](e, i T) error {
	if err := checkPositive("e", e); err != nil {
		return err
	}
	return checkPositive("i", i)
}

// checkLen is rule I6: a slice has the length expected.
func checkLen[T any](name string, s []T, expected int) error {
	if len(s) == expected {
		return nil
	}
	return &LengthMismatchError{Name: name, Expected: expected, Found: len(s)}
}

func noValue() error { return &NoValueError{Reason: "a result is not finite in the type"} }

// value implements rule I7 for a scalar result.
func value[T Float](v T) (T, error) {
	if isFinite(v) {
		return v, nil
	}
	return 0, noValue()
}
