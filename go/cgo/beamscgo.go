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
    case 0: code=rm_beams_reactions##SUFFIX(&beam,&re,d); break; \
    case 1: code=rm_beams_at##SUFFIX(&beam,array[0],array[1],array[2],&response,d); break; \
    case 2: code=rm_beams_extremes##SUFFIX(&beam,array[0],array[1],&ex,d); break; \
    case 3: code=rm_beams_search_extremes##SUFFIX(&beam,array[0],array[1],array+2,na-2,&ex,d); break; \
    case 4: code=rm_beams_loaded_reactions##SUFFIX(&loaded,&re,d); break; \
    case 5: code=rm_beams_loaded_at##SUFFIX(&loaded,array[0],array[1],array[2],&response,d); break; \
    case 6: code=rm_beams_loaded_extremes##SUFFIX(&loaded,array[0],array[1],&ex,d); break; \
    case 7: code=rm_beams_influence_reaction_a##SUFFIX((R)c[0],(R)c[1],&response.shear,d); break; \
    case 8: code=rm_beams_influence_reaction_b##SUFFIX((R)c[0],(R)c[1],&response.shear,d); break; \
    case 9: code=rm_beams_influence_shear##SUFFIX((R)c[0],(R)c[1],(R)c[2],&response.shear,d); break; \
    case 10: code=rm_beams_influence_moment##SUFFIX((R)c[0],(R)c[1],(R)c[2],&response.shear,d); break; \
    case 11: code=rm_beams_moving_max_moment_at##SUFFIX((R)c[0],(R)c[1],array,n,array ? array+n : NULL,na-n,&mm,d); break; \
    case 12: code=rm_beams_moving_max_moment##SUFFIX((R)c[0],array,n,array ? array+n : NULL,na-n,&mm,d); break; \
    case 13: code=rm_beams_continuous_span_ends##SUFFIX(spans,nc/4,ends,d); break; \
    case 14: code=rm_beams_continuous_at##SUFFIX(spans,nc/4,n,array[0],array[1],array[2],&response,d); break; \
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
 "fmt"
 beams "github.com/ricemath/ricemath-beams-rust/go"
)

func detailError(code C.int32_t, d *C.rm_beams_error_detail) error {
 if code==0 { return nil }
 name,reason:=C.GoString(&d.field[0]),C.GoString(&d.reason[0])
 switch code&255 {
 case C.RM_BEAMS_INVALID_INPUT: return &beams.InvalidInputError{Name:name,Reason:reason}
 case C.RM_BEAMS_LENGTH_MISMATCH: return &beams.LengthMismatchError{Name:name,Expected:int(d.expected),Found:int(d.found)}
 case C.RM_BEAMS_NO_VALUE: return &beams.NoValueError{Reason:reason}
 default: return fmt.Errorf("C library status %s (code %d)",C.GoString(C.rm_beams_error_kind_name(code)),int(code))
 }
}

func invoke[T beams.Float](op,kind int,c,a []T,n int) ([64]T,error) {
 // Nonempty numeric buffers contain no pointers and remain live for the synchronous C call.
 ctor,call:=make([]C.double,max(1,len(c))),make([]C.double,max(1,len(a)))
 for i,v:=range c { ctor[i]=C.double(v) }; for i,v:=range a { call[i]=C.double(v) }
 var out [64]C.double; var detail C.rm_beams_error_detail; var code C.int32_t
 if T(1+0x1p-24)==T(1) { code=C.bridge32(C.int(op),C.uint(kind),&ctor[0],C.size_t(len(c)),&call[0],C.size_t(len(a)),C.size_t(n),&out[0],&detail) } else { code=C.bridge64(C.int(op),C.uint(kind),&ctor[0],C.size_t(len(c)),&call[0],C.size_t(len(a)),C.size_t(n),&out[0],&detail) }
 var result [64]T
 for i,v:=range out { result[i]=T(v) }
 return result,detailError(code,&detail)
}

// Beam is a checked C beam descriptor. Its methods call Rust; zero values are invalid.
type Beam[T beams.Float] struct { kind int; args []T; length T; loaded bool }
func newBeam[T beams.Float](kind int,args ...T) (Beam[T],error) {
 b:=Beam[T]{kind:kind,args:args,length:args[0]}
 if kind>=15 { b.length+=args[1] }
 _,err:=b.Reactions(); return b,err
}
func newLoadedBeam[T beams.Float](length T,supports beams.Supports,loads []beams.Load[T]) (Beam[T],error) {
 c:=make([]T,2,2+5*len(loads)); c[0],c[1]=length,T(supports)
 for _,l:=range loads {
  a:=[4]T{l.A,l.P,0,0}
  switch l.Kind { case beams.LoadPoint: case beams.LoadCouple: a[1]=l.M; case beams.LoadDistributed: a=[4]T{l.A1,l.A2,l.W1,l.W2} }
  c=append(c,T(l.Kind),a[0],a[1],a[2],a[3])
 }
 b:=Beam[T]{args:c,length:length,loaded:true}; _,err:=b.Reactions(); return b,err
}
// Length returns the total beam length.
func (b Beam[T]) Length() T { return b.length }
func (b Beam[T]) run(op int,a []T) ([64]T,error) { if b.loaded { op+=4 }; return invoke(op,b.kind,b.args,a,0) }
// Reactions returns support forces and moments, or a beams error.
func (b Beam[T]) Reactions() (beams.Reactions[T],error) { y,e:=b.run(0,nil); return beams.Reactions[T]{ForceA:y[0],ForceB:y[1],MomentA:y[2],MomentB:y[3]},e }
// At returns the response at x with stiffness e and i, or a beams error.
func (b Beam[T]) At(x,e,i T) (beams.Response[T],error) { y,err:=b.run(1,[]T{x,e,i}); return response(y),err }
// Extremes returns Rust extreme values, using its search where needed.
func (b Beam[T]) Extremes(e,i T) (beams.Extremes[T],error) { y,err:=b.run(2,[]T{e,i}); return extreme(y),err }
func response[T beams.Float](y [64]T) beams.Response[T] { return beams.Response[T]{Shear:y[0],Moment:y[1],Slope:y[2],Deflection:y[3]} }
func extreme[T beams.Float](y [64]T) beams.Extremes[T] { return beams.Extremes[T]{Moment:beams.Extreme[T]{Value:y[0],X:y[1]},Deflection:beams.Extreme[T]{Value:y[2],X:y[3]}} }
func search[T beams.Float](b Beam[T],e,i T,couples []T) (beams.Extremes[T],error) {
 if b.loaded { return beams.Extremes[T]{},&beams.InvalidInputError{Name:"beam",Reason:"explicit search requires a C beam kind; use loaded Extremes"} }
 y,err:=invoke(3,b.kind,b.args,append([]T{e,i},couples...),0); return extreme(y),err
}
func influence[T beams.Float](name string,c []T) (T,error) {
 op:=map[string]int{"influence_reaction_a":7,"influence_reaction_b":8,"influence_shear":9,"influence_moment":10}[name]
 y,err:=invoke(op,0,c,nil,0); return y[0],err
}
func moving[T beams.Float](span,section T,axles,spacings []T,at bool) (beams.MovingMoment[T],error) {
 op:=12; if at { op=11 }; a:=append(append([]T{},axles...),spacings...)
 y,err:=invoke(op,0,[]T{span,section},a,len(axles)); return beams.MovingMoment[T]{Value:y[0],Section:y[1],Front:y[2]},err
}
func packedSpans[T beams.Float](spans []beams.SpanLoad[T]) []T {
 c:=make([]T,0,4*len(spans)); for _,s:=range spans { c=append(c,s.Length,s.W,s.P,s.A) }; return c
}
func continuousSpanEnds[T beams.Float](spans []beams.SpanLoad[T]) ([]beams.SpanEnds[T],error) {
 y,err:=invoke(13,0,packedSpans(spans),nil,0); if err!=nil { return nil,err }
 out:=make([]beams.SpanEnds[T],len(spans)); for i:=range out { out[i]=beams.SpanEnds[T]{MomentLeft:y[4*i],MomentRight:y[4*i+1],ShearLeft:y[4*i+2],ShearRight:y[4*i+3]} }; return out,nil
}
func continuousAt[T beams.Float](spans []beams.SpanLoad[T],span int,x,e,i T) (beams.Response[T],error) {
 y,err:=invoke(14,0,packedSpans(spans),[]T{x,e,i},span); return response(y),err
}
