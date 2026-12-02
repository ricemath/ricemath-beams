package beams

import (
	"errors"
	"fmt"
)

// Sentinel errors identify the three Rust error variants through errors.Is.
var (
	ErrInvalidInput   = errors.New("invalid input")
	ErrLengthMismatch = errors.New("length mismatch")
	ErrNoValue        = errors.New("no value")
)

// InvalidInputError describes an input outside its domain.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string {
	return fmt.Sprintf("invalid input %s: %s", e.Name, e.Reason)
}

// Is reports whether target is ErrInvalidInput.
func (*InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// LengthMismatchError describes a slice with an incorrect length.
type LengthMismatchError struct {
	Name            string
	Expected, Found int
}

func (e *LengthMismatchError) Error() string {
	return fmt.Sprintf("slice %s has length %d, needed is %d", e.Name, e.Found, e.Expected)
}

// Is reports whether target is ErrLengthMismatch.
func (*LengthMismatchError) Is(target error) bool { return target == ErrLengthMismatch }

// NoValueError describes a result that cannot be represented.
type NoValueError struct{ Reason string }

func (e *NoValueError) Error() string { return "no value: " + e.Reason }

// Is reports whether target is ErrNoValue.
func (*NoValueError) Is(target error) bool { return target == ErrNoValue }
