package beams_test

import (
	"errors"
	"fmt"

	beams "github.com/ricemath/ricemath-beams-rust/go"
)

func ExampleInfluenceReactionA() {
	// docs:start
	reaction, err := beams.InfluenceReactionA[float64](1, 0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("reaction A %.10g\n", reaction)
	// docs:end

	// Output:
	// reaction A 1
}

func ExampleSearchExtremes() {
	beam, err := beams.NewSimplePoint[float64](1, 0.5, 1)
	if err != nil {
		panic(err)
	}
	extremes, err := beams.SearchExtremes[float64](beam, 1, 1, nil)
	if err != nil {
		panic(err)
	}
	fmt.Printf("moment %.10g at %.10g; deflection %.10g at %.10g\n",
		extremes.Moment.Value, extremes.Moment.X,
		extremes.Deflection.Value, extremes.Deflection.X)
	// Output:
	// moment 0.25 at 0.5; deflection -0.02083333333 at 0.5
}

func ExampleContinuousSpanEnds() {
	ends, err := beams.ContinuousSpanEnds([]beams.SpanLoad[float64]{
		{Length: 5, W: 2, P: 0, A: 0},
	})
	if err != nil {
		panic(err)
	}
	for span, end := range ends {
		fmt.Printf("span %d moments %.10g %.10g; shears %.10g %.10g\n",
			span, end.MomentLeft, end.MomentRight, end.ShearLeft, end.ShearRight)
	}
	// Output:
	// span 0 moments 0 0; shears 5 -5
}

func Example_errors() {
	// docs:start
	_, err := beams.InfluenceReactionA[float64](0, 0)
	fmt.Printf("invalid input: %t\n", errors.Is(err, beams.ErrInvalidInput))
	var input *beams.InvalidInputError
	if errors.As(err, &input) {
		fmt.Printf("%s: %s\n", input.Name, input.Reason)
	}
	// docs:end

	// Output:
	// invalid input: true
	// span: must be finite and greater than 0
}
