//go:build cgo

package beamscgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_beams_capi.a -ldl -lpthread -lm
#include "ricemath_beams.h"
#include <stdlib.h>

// Each bridge owns its temporary arrays and detail belongs exclusively to this call.
#define BRIDGE(NAME, R, SUFFIX, B, L, LB, RE, RESP, EX, MM, SL, SE) \
static int32_t NAME(int op, unsigned kind, const double *c, size_t nc, const double *a, size_t na, size_t n, double *out, rm_beams_error_detail *d) { \
    B beam = {0}; RE re = {0}; RESP response = {0}; EX ex = {0}; MM mm = {0}; \
    SL spans[16] = {{0}}; SE ends[16] = {{0}}; LB loaded = {0}; \
    R *array = NULL; L *loads = NULL; int32_t code = 0; \
    if (na) { array = calloc(na, sizeof(R)); if (!array) return RM_BEAMS_NO_VALUE; for (size_t j=0;j<na;j++) array[j]=(R)a[j]; } \
    if (op < 4) { beam.kind=kind; for (size_t j=0;j<nc && j<4;j++) beam.args[j]=(R)c[j]; } \
    if (op >= 4 && op <= 6) { \
        size_t count=(nc-2)/5; if (count) { loads=calloc(count,sizeof(L)); if (!loads) { free(array); return RM_BEAMS_NO_VALUE; } } \
        for (size_t j=0;j<count;j++) { loads[j].kind=(uint32_t)c[2+5*j]; for (size_t k=0;k<4;k++) loads[j].args[k]=(R)c[3+5*j+k]; } \
        loaded.length=(R)c[0]; loaded.supports=(uint32_t)c[1]; loaded.loads=loads; loaded.count=count; \
    } \
    if (op >= 13) { for (size_t j=0;j<nc/4 && j<16;j++) { spans[j].length=(R)c[4*j]; spans[j].w=(R)c[4*j+1]; spans[j].p=(R)c[4*j+2]; spans[j].a=(R)c[4*j+3]; } } \
    switch (op) { \
    case 0: code=rm_beams_reactions##SUFFIX(&beam,&re,d); break; case 1: code=rm_beams_at##SUFFIX(&beam,array[0],array[1],array[2],&response,d); break; case 2: code=rm_beams_extremes##SUFFIX(&beam,array[0],array[1],&ex,d); break; case 3: code=rm_beams_search_extremes##SUFFIX(&beam,array[0],array[1],array+2,na-2,&ex,d); break; case 4: code=rm_beams_loaded_reactions##SUFFIX(&loaded,&re,d); break; case 5: code=rm_beams_loaded_at##SUFFIX(&loaded,array[0],array[1],array[2],&response,d); break; case 6: code=rm_beams_loaded_extremes##SUFFIX(&loaded,array[0],array[1],&ex,d); break; case 7: code=rm_beams_influence_reaction_a##SUFFIX((R)c[0],(R)c[1],&response.shear,d); break; case 8: code=rm_beams_influence_reaction_b##SUFFIX((R)c[0],(R)c[1],&response.shear,d); break; case 9: code=rm_beams_influence_shear##SUFFIX((R)c[0],(R)c[1],(R)c[2],&response.shear,d); break; case 10: code=rm_beams_influence_moment##SUFFIX((R)c[0],(R)c[1],(R)c[2],&response.shear,d); break; case 11: code=rm_beams_moving_max_moment_at##SUFFIX((R)c[0],(R)c[1],array,n,array ? array+n : NULL,na-n,&mm,d); break; case 12: code=rm_beams_moving_max_moment##SUFFIX((R)c[0],array,n,array ? array+n : NULL,na-n,&mm,d); break; case 13: code=rm_beams_continuous_span_ends##SUFFIX(spans,nc/4,ends,d); break; case 14: code=rm_beams_continuous_at##SUFFIX(spans,nc/4,n,array[0],array[1],array[2],&response,d); break; \
    } \
    if (!code) { \
        if (op==0 || op==4) { out[0]=re.force_a; out[1]=re.force_b; out[2]=re.moment_a; out[3]=re.moment_b; } \
        else if (op==2 || op==3 || op==6) { out[0]=ex.moment_value; out[1]=ex.moment_x; out[2]=ex.deflection_value; out[3]=ex.deflection_x; } \
        else if (op==11 || op==12) { out[0]=mm.value; out[1]=mm.section; out[2]=mm.front; } \
        else if (op==13) { for (size_t j=0;j<nc/4;j++) { out[4*j]=ends[j].moment_left; out[4*j+1]=ends[j].moment_right; out[4*j+2]=ends[j].shear_left; out[4*j+3]=ends[j].shear_right; } } \
        else { out[0]=response.shear; out[1]=response.moment; out[2]=response.slope; out[3]=response.deflection; } \
    } \
    free(loads); free(array); return code; \
}
BRIDGE(bridge64, double, , rm_beams_beam, rm_beams_load, rm_beams_loaded_beam, rm_beams_reactions_t, rm_beams_response, rm_beams_extremes_t, rm_beams_moving_moment, rm_beams_span_load, rm_beams_span_ends)
BRIDGE(bridge32, float, _f32, rm_beams_beam_f32, rm_beams_load_f32, rm_beams_loaded_beam_f32, rm_beams_reactions_f32_t, rm_beams_response_f32, rm_beams_extremes_f32_t, rm_beams_moving_moment_f32, rm_beams_span_load_f32, rm_beams_span_ends_f32)
*/
import "C"

import (
	"errors"
	"fmt"

	beams "github.com/ricemath/ricemath-beams-rust/go"
)

func detailError(code C.int32_t, d *C.rm_beams_error_detail) error {
	if code == 0 {
		return nil
	}
	name, reason := C.GoString(&d.field[0]), C.GoString(&d.reason[0])
	switch code & 255 {
	case C.RM_BEAMS_INVALID_INPUT:
		return &beams.InvalidInputError{Name: name, Reason: reason}
	case C.RM_BEAMS_LENGTH_MISMATCH:
		return &beams.LengthMismatchError{Name: name, Expected: int(d.expected), Found: int(d.found)}
	case C.RM_BEAMS_NO_VALUE:
		return &beams.NoValueError{Reason: reason}
	default:
		return fmt.Errorf("c library status %s (code %d)", C.GoString(C.rm_beams_error_kind_name(code)), int(code))
	}
}

func invoke[T beams.Float](op, kind int, c, a []T, n int) ([64]T, error) {
	// Nonempty numeric buffers contain no pointers and remain live for the synchronous C call.
	ctor, call := make([]C.double, max(1, len(c))), make([]C.double, max(1, len(a)))
	for i, v := range c {
		ctor[i] = C.double(v)
	}
	for i, v := range a {
		call[i] = C.double(v)
	}
	var out [64]C.double
	var detail C.rm_beams_error_detail
	var code C.int32_t
	if T(1+0x1p-24) == T(1) {
		code = C.bridge32(C.int(op), C.uint(kind), &ctor[0], C.size_t(len(c)), &call[0], C.size_t(len(a)), C.size_t(n), &out[0], &detail)
	} else {
		code = C.bridge64(C.int(op), C.uint(kind), &ctor[0], C.size_t(len(c)), &call[0], C.size_t(len(a)), C.size_t(n), &out[0], &detail)
	}
	var result [64]T
	for i, v := range out {
		result[i] = T(v)
	}
	return result, detailError(code, &detail)
}

// Beam is a checked C beam descriptor. Its methods call Rust; zero values are invalid.
type Beam[T beams.Float] struct {
	kind   int
	args   []T
	length T
	loaded bool
}

func newBeam[T beams.Float](kind int, args ...T) (Beam[T], error) {
	b := Beam[T]{kind: kind, args: args, length: args[0]}
	if kind >= 15 {
		b.length += args[1]
	}
	_, err := b.Reactions()
	if errors.Is(err, beams.ErrNoValue) {
		err = nil
	}
	return b, err
}

func newLoadedBeam[T beams.Float](length T, supports beams.Supports, loads []beams.Load[T]) (Beam[T], error) {
	c := make([]T, 2, 2+5*len(loads))
	c[0], c[1] = length, T(supports)
	for _, l := range loads {
		a := [4]T{l.A, l.P, 0, 0}
		switch l.Kind {
		case beams.LoadPoint:
		case beams.LoadCouple:
			a[1] = l.M
		case beams.LoadDistributed:
			a = [4]T{l.A1, l.A2, l.W1, l.W2}
		}
		c = append(c, T(l.Kind), a[0], a[1], a[2], a[3])
	}
	b := Beam[T]{args: c, length: length, loaded: true}
	_, err := b.Reactions()
	if errors.Is(err, beams.ErrNoValue) {
		err = nil
	}
	return b, err
}

// Length returns the total beam length.
func (b Beam[T]) Length() T { return b.length }

func (b Beam[T]) run(op int, a []T) ([64]T, error) {
	if b.loaded {
		op += 4
	}
	return invoke(op, b.kind, b.args, a, 0)
}

// Reactions returns support forces and moments, or a beams error.
func (b Beam[T]) Reactions() (beams.Reactions[T], error) {
	y, e := b.run(0, nil)
	return beams.Reactions[T]{ForceA: y[0], ForceB: y[1], MomentA: y[2], MomentB: y[3]}, e
}

// At returns the response at x with stiffness e and i, or a beams error.
func (b Beam[T]) At(x, e, i T) (beams.Response[T], error) {
	y, err := b.run(1, []T{x, e, i})
	return response(y), err
}

// Extremes returns Rust extreme values, using its search where needed.
func (b Beam[T]) Extremes(e, i T) (beams.Extremes[T], error) {
	y, err := b.run(2, []T{e, i})
	return extreme(y), err
}

func response[T beams.Float](y [64]T) beams.Response[T] {
	return beams.Response[T]{Shear: y[0], Moment: y[1], Slope: y[2], Deflection: y[3]}
}

func extreme[T beams.Float](y [64]T) beams.Extremes[T] {
	return beams.Extremes[T]{Moment: beams.Extreme[T]{Value: y[0], X: y[1]}, Deflection: beams.Extreme[T]{Value: y[2], X: y[3]}}
}

func search[T beams.Float](b Beam[T], e, i T, couples []T) (beams.Extremes[T], error) {
	if b.loaded {
		return beams.Extremes[T]{}, &beams.InvalidInputError{Name: "beam", Reason: "explicit search requires a C beam kind; use loaded Extremes"}
	}
	y, err := invoke(3, b.kind, b.args, append([]T{e, i}, couples...), 0)
	return extreme(y), err
}

func influence[T beams.Float](name string, c []T) (T, error) {
	op := map[string]int{"influence_reaction_a": 7, "influence_reaction_b": 8, "influence_shear": 9, "influence_moment": 10}[name]
	y, err := invoke(op, 0, c, nil, 0)
	return y[0], err
}

func moving[T beams.Float](span, section T, axles, spacings []T, at bool) (beams.MovingMoment[T], error) {
	op := 12
	if at {
		op = 11
	}
	a := append(append([]T{}, axles...), spacings...)
	y, err := invoke(op, 0, []T{span, section}, a, len(axles))
	return beams.MovingMoment[T]{Value: y[0], Section: y[1], Front: y[2]}, err
}

func packedSpans[T beams.Float](spans []beams.SpanLoad[T]) []T {
	c := make([]T, 0, 4*len(spans))
	for _, s := range spans {
		c = append(c, s.Length, s.W, s.P, s.A)
	}
	return c
}

func continuousSpanEnds[T beams.Float](spans []beams.SpanLoad[T]) ([]beams.SpanEnds[T], error) {
	y, err := invoke(13, 0, packedSpans(spans), nil, 0)
	if err != nil {
		return nil, err
	}
	out := make([]beams.SpanEnds[T], len(spans))
	for i := range out {
		out[i] = beams.SpanEnds[T]{MomentLeft: y[4*i], MomentRight: y[4*i+1], ShearLeft: y[4*i+2], ShearRight: y[4*i+3]}
	}
	return out, nil
}

func continuousAt[T beams.Float](spans []beams.SpanLoad[T], span int, x, e, i T) (beams.Response[T], error) {
	y, err := invoke(14, 0, packedSpans(spans), []T{x, e, i}, span)
	return response(y), err
}

// NewSimplePoint constructs the corresponding checked Rust beam.
func NewSimplePoint(span, a, p float64) (Beam[float64], error) { return newBeam(0, span, a, p) }

// NewSimpleUniform constructs the corresponding checked Rust beam.
func NewSimpleUniform(span, w float64) (Beam[float64], error) { return newBeam(1, span, w) }

// NewSimplePartialUniform constructs the corresponding checked Rust beam.
func NewSimplePartialUniform(span, a1, a2, w float64) (Beam[float64], error) {
	return newBeam(2, span, a1, a2, w)
}

// NewSimpleTriangular constructs the corresponding checked Rust beam.
func NewSimpleTriangular(span, w float64) (Beam[float64], error) { return newBeam(3, span, w) }

// NewSimpleCouple constructs the corresponding checked Rust beam.
func NewSimpleCouple(span, a, m float64) (Beam[float64], error) { return newBeam(4, span, a, m) }

// NewSimpleEndMoments constructs the corresponding checked Rust beam.
func NewSimpleEndMoments(span, ma, mb float64) (Beam[float64], error) {
	return newBeam(5, span, ma, mb)
}

// NewCantileverPoint constructs the corresponding checked Rust beam.
func NewCantileverPoint(length, a, p float64) (Beam[float64], error) { return newBeam(6, length, a, p) }

// NewCantileverUniform constructs the corresponding checked Rust beam.
func NewCantileverUniform(length, w float64) (Beam[float64], error) { return newBeam(7, length, w) }

// NewCantileverEndCouple constructs the corresponding checked Rust beam.
func NewCantileverEndCouple(length, m float64) (Beam[float64], error) { return newBeam(8, length, m) }

// NewCantileverPartialUniform constructs the corresponding checked Rust beam.
func NewCantileverPartialUniform(length, a1, a2, w float64) (Beam[float64], error) {
	return newBeam(9, length, a1, a2, w)
}

// NewCantileverTriangular constructs the corresponding checked Rust beam.
func NewCantileverTriangular(length, w float64) (Beam[float64], error) { return newBeam(10, length, w) }

// NewFixedPoint constructs the corresponding checked Rust beam.
func NewFixedPoint(span, a, p float64) (Beam[float64], error) { return newBeam(11, span, a, p) }

// NewFixedUniform constructs the corresponding checked Rust beam.
func NewFixedUniform(span, w float64) (Beam[float64], error) { return newBeam(12, span, w) }

// NewProppedPoint constructs the corresponding checked Rust beam.
func NewProppedPoint(span, a, p float64) (Beam[float64], error) { return newBeam(13, span, a, p) }

// NewProppedUniform constructs the corresponding checked Rust beam.
func NewProppedUniform(span, w float64) (Beam[float64], error) { return newBeam(14, span, w) }

// NewOverhangPoint constructs the corresponding checked Rust beam.
func NewOverhangPoint(span, overhang, p float64) (Beam[float64], error) {
	return newBeam(15, span, overhang, p)
}

// NewOverhangUniform constructs the corresponding checked Rust beam.
func NewOverhangUniform(span, overhang, w float64) (Beam[float64], error) {
	return newBeam(16, span, overhang, w)
}

// NewLoadedBeam calls Rust and returns the result or a beams error.
func NewLoadedBeam(length float64, supports beams.Supports, loads []beams.Load[float64]) (Beam[float64], error) {
	return newLoadedBeam(length, supports, loads)
}

// LoadedBeamSimple calls Rust and returns the result or a beams error.
func LoadedBeamSimple(length float64, loads []beams.Load[float64]) (Beam[float64], error) {
	return newLoadedBeam(length, beams.SupportsSimpleSimple, loads)
}

// SearchExtremes calls Rust and returns the result or a beams error.
func SearchExtremes(beam Beam[float64], e, i float64, couples []float64) (beams.Extremes[float64], error) {
	return search(beam, e, i, couples)
}

// InfluenceReactionA calls Rust and returns the result or a beams error.
func InfluenceReactionA(span, loadX float64) (float64, error) {
	return influence("influence_reaction_a", []float64{span, loadX})
}

// InfluenceReactionB calls Rust and returns the result or a beams error.
func InfluenceReactionB(span, loadX float64) (float64, error) {
	return influence("influence_reaction_b", []float64{span, loadX})
}

// InfluenceShear calls Rust and returns the result or a beams error.
func InfluenceShear(span, section, loadX float64) (float64, error) {
	return influence("influence_shear", []float64{span, section, loadX})
}

// InfluenceMoment calls Rust and returns the result or a beams error.
func InfluenceMoment(span, section, loadX float64) (float64, error) {
	return influence("influence_moment", []float64{span, section, loadX})
}

// MovingMaxMomentAt calls Rust and returns the result or a beams error.
func MovingMaxMomentAt(span, section float64, axles, spacings []float64) (beams.MovingMoment[float64], error) {
	return moving(span, section, axles, spacings, true)
}

// MovingMaxMoment calls Rust and returns the result or a beams error.
func MovingMaxMoment(span float64, axles, spacings []float64) (beams.MovingMoment[float64], error) {
	return moving(span, 0, axles, spacings, false)
}

// ContinuousSpanEnds calls Rust and returns the result or a beams error.
func ContinuousSpanEnds(spans []beams.SpanLoad[float64]) ([]beams.SpanEnds[float64], error) {
	return continuousSpanEnds(spans)
}

// ContinuousAt calls Rust and returns the result or a beams error.
func ContinuousAt(spans []beams.SpanLoad[float64], span int, x, e, i float64) (beams.Response[float64], error) {
	return continuousAt(spans, span, x, e, i)
}

// NewSimplePointF32 constructs the corresponding checked Rust beam.
func NewSimplePointF32(span, a, p float32) (Beam[float32], error) { return newBeam(0, span, a, p) }

// NewSimpleUniformF32 constructs the corresponding checked Rust beam.
func NewSimpleUniformF32(span, w float32) (Beam[float32], error) { return newBeam(1, span, w) }

// NewSimplePartialUniformF32 constructs the corresponding checked Rust beam.
func NewSimplePartialUniformF32(span, a1, a2, w float32) (Beam[float32], error) {
	return newBeam(2, span, a1, a2, w)
}

// NewSimpleTriangularF32 constructs the corresponding checked Rust beam.
func NewSimpleTriangularF32(span, w float32) (Beam[float32], error) { return newBeam(3, span, w) }

// NewSimpleCoupleF32 constructs the corresponding checked Rust beam.
func NewSimpleCoupleF32(span, a, m float32) (Beam[float32], error) { return newBeam(4, span, a, m) }

// NewSimpleEndMomentsF32 constructs the corresponding checked Rust beam.
func NewSimpleEndMomentsF32(span, ma, mb float32) (Beam[float32], error) {
	return newBeam(5, span, ma, mb)
}

// NewCantileverPointF32 constructs the corresponding checked Rust beam.
func NewCantileverPointF32(length, a, p float32) (Beam[float32], error) {
	return newBeam(6, length, a, p)
}

// NewCantileverUniformF32 constructs the corresponding checked Rust beam.
func NewCantileverUniformF32(length, w float32) (Beam[float32], error) { return newBeam(7, length, w) }

// NewCantileverEndCoupleF32 constructs the corresponding checked Rust beam.
func NewCantileverEndCoupleF32(length, m float32) (Beam[float32], error) {
	return newBeam(8, length, m)
}

// NewCantileverPartialUniformF32 constructs the corresponding checked Rust beam.
func NewCantileverPartialUniformF32(length, a1, a2, w float32) (Beam[float32], error) {
	return newBeam(9, length, a1, a2, w)
}

// NewCantileverTriangularF32 constructs the corresponding checked Rust beam.
func NewCantileverTriangularF32(length, w float32) (Beam[float32], error) {
	return newBeam(10, length, w)
}

// NewFixedPointF32 constructs the corresponding checked Rust beam.
func NewFixedPointF32(span, a, p float32) (Beam[float32], error) { return newBeam(11, span, a, p) }

// NewFixedUniformF32 constructs the corresponding checked Rust beam.
func NewFixedUniformF32(span, w float32) (Beam[float32], error) { return newBeam(12, span, w) }

// NewProppedPointF32 constructs the corresponding checked Rust beam.
func NewProppedPointF32(span, a, p float32) (Beam[float32], error) { return newBeam(13, span, a, p) }

// NewProppedUniformF32 constructs the corresponding checked Rust beam.
func NewProppedUniformF32(span, w float32) (Beam[float32], error) { return newBeam(14, span, w) }

// NewOverhangPointF32 constructs the corresponding checked Rust beam.
func NewOverhangPointF32(span, overhang, p float32) (Beam[float32], error) {
	return newBeam(15, span, overhang, p)
}

// NewOverhangUniformF32 constructs the corresponding checked Rust beam.
func NewOverhangUniformF32(span, overhang, w float32) (Beam[float32], error) {
	return newBeam(16, span, overhang, w)
}

// NewLoadedBeamF32 calls Rust and returns the result or a beams error.
func NewLoadedBeamF32(length float32, supports beams.Supports, loads []beams.Load[float32]) (Beam[float32], error) {
	return newLoadedBeam(length, supports, loads)
}

// LoadedBeamSimpleF32 calls Rust and returns the result or a beams error.
func LoadedBeamSimpleF32(length float32, loads []beams.Load[float32]) (Beam[float32], error) {
	return newLoadedBeam(length, beams.SupportsSimpleSimple, loads)
}

// SearchExtremesF32 calls Rust and returns the result or a beams error.
func SearchExtremesF32(beam Beam[float32], e, i float32, couples []float32) (beams.Extremes[float32], error) {
	return search(beam, e, i, couples)
}

// InfluenceReactionAF32 calls Rust and returns the result or a beams error.
func InfluenceReactionAF32(span, loadX float32) (float32, error) {
	return influence("influence_reaction_a", []float32{span, loadX})
}

// InfluenceReactionBF32 calls Rust and returns the result or a beams error.
func InfluenceReactionBF32(span, loadX float32) (float32, error) {
	return influence("influence_reaction_b", []float32{span, loadX})
}

// InfluenceShearF32 calls Rust and returns the result or a beams error.
func InfluenceShearF32(span, section, loadX float32) (float32, error) {
	return influence("influence_shear", []float32{span, section, loadX})
}

// InfluenceMomentF32 calls Rust and returns the result or a beams error.
func InfluenceMomentF32(span, section, loadX float32) (float32, error) {
	return influence("influence_moment", []float32{span, section, loadX})
}

// MovingMaxMomentAtF32 calls Rust and returns the result or a beams error.
func MovingMaxMomentAtF32(span, section float32, axles, spacings []float32) (beams.MovingMoment[float32], error) {
	return moving(span, section, axles, spacings, true)
}

// MovingMaxMomentF32 calls Rust and returns the result or a beams error.
func MovingMaxMomentF32(span float32, axles, spacings []float32) (beams.MovingMoment[float32], error) {
	return moving(span, 0, axles, spacings, false)
}

// ContinuousSpanEndsF32 calls Rust and returns the result or a beams error.
func ContinuousSpanEndsF32(spans []beams.SpanLoad[float32]) ([]beams.SpanEnds[float32], error) {
	return continuousSpanEnds(spans)
}

// ContinuousAtF32 calls Rust and returns the result or a beams error.
func ContinuousAtF32(spans []beams.SpanLoad[float32], span int, x, e, i float32) (beams.Response[float32], error) {
	return continuousAt(spans, span, x, e, i)
}
