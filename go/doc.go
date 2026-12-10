// Package beams calculates the response of Euler-Bernoulli beams. It is a
// port of the Rust crate ricemath-beams in the same repository.
//
// The package has no units. Give lengths, forces, e (the modulus of
// elasticity) and i (the second moment of area) in one consistent unit
// system. The package is pure Go and uses only the standard library. It
// needs no cgo and no other module.
//
// # Types
//
// The type set [Float] admits float32 and float64, and named types with
// those underlying types. Each numeric type and function takes a type
// parameter T Float.
//
// Beam types have checked constructors, for example [NewSimplePoint] and
// [NewSimpleUniform]. They satisfy the interface [Beam]. A [LoadedBeam]
// holds a list of [Load] values. The functions [SearchExtremes],
// [ContinuousSpanEnds], [ContinuousAt] and [ContinuousExtremes] find extreme
// values and solve continuous beams. The influence functions and the moving
// load functions, for example [InfluenceReactionA] and [MovingMaxMoment],
// give influence lines and the largest moment of a moving load.
//
// # Errors
//
// A function returns a result and an error. A successful call returns nil.
// The sentinels [ErrInvalidInput], [ErrLengthMismatch] and [ErrNoValue] name
// the categories. Use [errors.Is] for a category. Use [errors.As] with
// [InvalidInputError], [LengthMismatchError] or [NoValueError] to read the
// fields, also through %w wrapping.
//
// # Examples
//
// The examples in example_test.go show the first calls to make. Each
// example is checked by go test.
package beams
