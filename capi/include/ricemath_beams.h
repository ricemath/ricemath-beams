/*
 * ricemath_beams.h: C99 declarations of the C library of ricemath-beams (written by hand).
 * Names ending in _f32 use float; plain names use double.
 * The _ratio and _i64 scalar input forms return rounded double results.
 *
 * Computing functions take caller-owned error detail as the last argument.
 * A null detail pointer is allowed; nonnull detail must be writable and separate from all arguments.
 * Use one detail struct per call in progress.
 * The library stores no error state between calls.
 * Return codes: 0 is success; otherwise kind + 256 * (argument position + 1).
 * Positions are zero-based among all C arguments, including output pointers.
 * With no applicable argument the code is the kind alone (panic: 5, unknown error: 6).
 * rm_beams_error_kind(code) gives code & 255; rm_beams_error_kind_name(code) gives its text.
 * Kinds (rm_beams_status_name takes a kind):
 *   0 ok             1 invalid_input  2 length_mismatch  3 no_value
 *   4 null_pointer   5 panic          6 unknown_error
 * Beam kinds: rm_beams_beam.kind is RM_BEAMS_SIMPLE_POINT (0) to RM_BEAMS_OVERHANG_UNIFORM (16);
 *   args holds the constructor arguments of the Rust type in order; unused items are ignored.
 * Load kinds, with their args: 0 point {a, p}; 1 couple {a, m}; 2 distributed {a1, a2, w1, w2}.
 * Support codes: 0 simple-simple, 1 fixed-free, 2 fixed-fixed, 3 fixed-simple.
 * Output rule: status 0 writes *out (continuous_span_ends and continuous_extremes: n items, n at most 16);
 *   no write for another status. An output must not overlap an input.
 * Null rule: a null array with count 0 is empty; another null pointer gives kind 4
 *   with its argument position. A null beam is checked before a null out.
 * Alias rule: in a function with beam, an error name absent from the C argument list
 *   refers to *beam (kind, args, span, w, p, a, a1, a2, m, ma, mb, overhang,
 *   length, supports, loads, or couples when no couples argument exists), position 0.
 *   This includes null beam->loads. Without beam, an unmatched name has no position.
 * Thread rule: the library has no state; a returned code can be decoded on any thread.
 * Sign rules (PLAN.md):
 *   S1: x is measured from the left end of the beam, 0 <= x <= length.
 *   S2: a positive point force p and distributed load w act downward; a positive couple m is clockwise.
 *   S3: a support force (force_a, force_b) is positive upward.
 *   S4: shear V sums the upward forces left of the section (dM/dx = V); see PLAN.md for the ends.
 *   S5: a positive bending moment M is sagging; moment_a and moment_b are the moments at fixed supports.
 *   S6: a positive deflection is upward, and E I * deflection'' = M.
 *   S7: the slope is the derivative of the deflection (radians, positive counterclockwise).
 * Strings returned by the library are static and must not be freed.
 */
#ifndef RICEMATH_BEAMS_H
#define RICEMATH_BEAMS_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define RM_BEAMS_OK 0
#define RM_BEAMS_INVALID_INPUT 1
#define RM_BEAMS_LENGTH_MISMATCH 2
#define RM_BEAMS_NO_VALUE 3
#define RM_BEAMS_NULL_POINTER 4
#define RM_BEAMS_PANIC 5
#define RM_BEAMS_UNKNOWN_ERROR 6

#define RM_BEAMS_DETAIL_EXPECTED 1u
#define RM_BEAMS_DETAIL_FOUND 2u
#define RM_BEAMS_DETAIL_INDEX 4u
#define RM_BEAMS_DETAIL_EXPECTED_VALUE 8u
#define RM_BEAMS_DETAIL_FOUND_VALUE 16u

/* Numeric fields are valid only when their bit is set; otherwise they are zero. */
typedef struct rm_beams_error_detail {
    int32_t code;
    uint32_t set;
    uint64_t expected, found, index;
    double expected_value, found_value;
    char field[32];
    char reason[128];
} rm_beams_error_detail;

#define RM_BEAMS_SIMPLE_POINT 0
#define RM_BEAMS_SIMPLE_UNIFORM 1
#define RM_BEAMS_SIMPLE_PARTIAL_UNIFORM 2
#define RM_BEAMS_SIMPLE_TRIANGULAR 3
#define RM_BEAMS_SIMPLE_COUPLE 4
#define RM_BEAMS_SIMPLE_END_MOMENTS 5
#define RM_BEAMS_CANTILEVER_POINT 6
#define RM_BEAMS_CANTILEVER_UNIFORM 7
#define RM_BEAMS_CANTILEVER_END_COUPLE 8
#define RM_BEAMS_CANTILEVER_PARTIAL_UNIFORM 9
#define RM_BEAMS_CANTILEVER_TRIANGULAR 10
#define RM_BEAMS_FIXED_POINT 11
#define RM_BEAMS_FIXED_UNIFORM 12
#define RM_BEAMS_PROPPED_POINT 13
#define RM_BEAMS_PROPPED_UNIFORM 14
#define RM_BEAMS_OVERHANG_POINT 15
#define RM_BEAMS_OVERHANG_UNIFORM 16

#define RM_BEAMS_LOAD_POINT 0
#define RM_BEAMS_LOAD_COUPLE 1
#define RM_BEAMS_LOAD_DISTRIBUTED 2

#define RM_BEAMS_SIMPLE_SIMPLE 0
#define RM_BEAMS_FIXED_FREE 1
#define RM_BEAMS_FIXED_FIXED 2
#define RM_BEAMS_FIXED_SIMPLE 3

/* Cases of rm_beams_beam_check: one support layout with a point load (a, load) or a uniform load (load). */
#define RM_BEAMS_CASE_SIMPLE_POINT 0
#define RM_BEAMS_CASE_SIMPLE_UNIFORM 1
#define RM_BEAMS_CASE_CANTILEVER_POINT 2
#define RM_BEAMS_CASE_CANTILEVER_UNIFORM 3
#define RM_BEAMS_CASE_FIXED_POINT 4
#define RM_BEAMS_CASE_FIXED_UNIFORM 5
#define RM_BEAMS_CASE_PROPPED_POINT 6
#define RM_BEAMS_CASE_PROPPED_UNIFORM 7

/* Node supports of the general stiffness method. */
#define RM_BEAMS_NODE_FREE 0
#define RM_BEAMS_NODE_PINNED 1
#define RM_BEAMS_NODE_FIXED 2

typedef struct rm_beams_beam { uint32_t kind; double args[4]; } rm_beams_beam;
typedef struct rm_beams_beam_f32 { uint32_t kind; float args[4]; } rm_beams_beam_f32;

/* These typedefs end in _t to avoid collisions with the evaluation functions. */
typedef struct rm_beams_reactions { double force_a, force_b, moment_a, moment_b; } rm_beams_reactions_t;
typedef struct rm_beams_reactions_f32 { float force_a, force_b, moment_a, moment_b; } rm_beams_reactions_f32_t;

typedef struct rm_beams_response { double shear, moment, slope, deflection; } rm_beams_response;
typedef struct rm_beams_response_f32 { float shear, moment, slope, deflection; } rm_beams_response_f32;

typedef struct rm_beams_extremes { double moment_value, moment_x, deflection_value, deflection_x; } rm_beams_extremes_t;
typedef struct rm_beams_extremes_f32 { float moment_value, moment_x, deflection_value, deflection_x; } rm_beams_extremes_f32_t;

typedef struct rm_beams_load { uint32_t kind; double args[4]; } rm_beams_load;
typedef struct rm_beams_load_f32 { uint32_t kind; float args[4]; } rm_beams_load_f32;

typedef struct rm_beams_loaded_beam {
    double length;
    uint32_t supports;
    const rm_beams_load *loads;
    size_t count;
} rm_beams_loaded_beam;
typedef struct rm_beams_loaded_beam_f32 {
    float length;
    uint32_t supports;
    const rm_beams_load_f32 *loads;
    size_t count;
} rm_beams_loaded_beam_f32;

typedef struct rm_beams_moving_moment { double value, section, front; } rm_beams_moving_moment;
typedef struct rm_beams_moving_moment_f32 { float value, section, front; } rm_beams_moving_moment_f32;

typedef struct rm_beams_span_load { double length, w, p, a; } rm_beams_span_load;
typedef struct rm_beams_span_load_f32 { float length, w, p, a; } rm_beams_span_load_f32;

typedef struct rm_beams_span_ends { double moment_left, moment_right, shear_left, shear_right; } rm_beams_span_ends;
typedef struct rm_beams_span_ends_f32 { float moment_left, moment_right, shear_left, shear_right; } rm_beams_span_ends_f32;

typedef struct rm_beams_stiffness_span { double length, e, i; const rm_beams_load *loads; size_t count; } rm_beams_stiffness_span;
typedef struct rm_beams_stiffness_span_f32 { float length, e, i; const rm_beams_load_f32 *loads; size_t count; } rm_beams_stiffness_span_f32;
typedef struct rm_beams_span_solution { double force_a, force_b, moment_a, moment_b, deflection_a, slope_a, deflection_b, slope_b; } rm_beams_span_solution;
typedef struct rm_beams_span_solution_f32 { float force_a, force_b, moment_a, moment_b, deflection_a, slope_a, deflection_b, slope_b; } rm_beams_span_solution_f32;

/* The whole check of one beam. span_ratio is NaN and has_span_ratio is 0 when the deflection is 0. */
typedef struct rm_beams_beam_check_record { double force_a, force_b, moment_a, moment_b, largest_shear, moment_value, moment_x, deflection_value, deflection_x, stress, span_ratio; int32_t has_span_ratio; } rm_beams_beam_check_t;
typedef struct rm_beams_beam_check_record_f32 { float force_a, force_b, moment_a, moment_b, largest_shear, moment_value, moment_x, deflection_value, deflection_x, stress, span_ratio; int32_t has_span_ratio; } rm_beams_beam_check_f32_t;

/* Beam types. */
int32_t rm_beams_reactions(const rm_beams_beam *beam, rm_beams_reactions_t *out, rm_beams_error_detail *detail);
int32_t rm_beams_at(const rm_beams_beam *beam, double x, double e, double i, rm_beams_response *out, rm_beams_error_detail *detail);
int32_t rm_beams_extremes(const rm_beams_beam *beam, double e, double i, rm_beams_extremes_t *out, rm_beams_error_detail *detail);
int32_t rm_beams_search_extremes(const rm_beams_beam *beam, double e, double i, const double *couples, size_t count, rm_beams_extremes_t *out, rm_beams_error_detail *detail);
int32_t rm_beams_reactions_f32(const rm_beams_beam_f32 *beam, rm_beams_reactions_f32_t *out, rm_beams_error_detail *detail);
int32_t rm_beams_at_f32(const rm_beams_beam_f32 *beam, float x, float e, float i, rm_beams_response_f32 *out, rm_beams_error_detail *detail);
int32_t rm_beams_extremes_f32(const rm_beams_beam_f32 *beam, float e, float i, rm_beams_extremes_f32_t *out, rm_beams_error_detail *detail);
int32_t rm_beams_search_extremes_f32(const rm_beams_beam_f32 *beam, float e, float i, const float *couples, size_t count, rm_beams_extremes_f32_t *out, rm_beams_error_detail *detail);

/* Superposition engine. */
int32_t rm_beams_loaded_reactions(const rm_beams_loaded_beam *beam, rm_beams_reactions_t *out, rm_beams_error_detail *detail);
int32_t rm_beams_loaded_at(const rm_beams_loaded_beam *beam, double x, double e, double i, rm_beams_response *out, rm_beams_error_detail *detail);
int32_t rm_beams_loaded_extremes(const rm_beams_loaded_beam *beam, double e, double i, rm_beams_extremes_t *out, rm_beams_error_detail *detail);
int32_t rm_beams_loaded_reactions_f32(const rm_beams_loaded_beam_f32 *beam, rm_beams_reactions_f32_t *out, rm_beams_error_detail *detail);
int32_t rm_beams_loaded_at_f32(const rm_beams_loaded_beam_f32 *beam, float x, float e, float i, rm_beams_response_f32 *out, rm_beams_error_detail *detail);
int32_t rm_beams_loaded_extremes_f32(const rm_beams_loaded_beam_f32 *beam, float e, float i, rm_beams_extremes_f32_t *out, rm_beams_error_detail *detail);

/* Influence lines. */
int32_t rm_beams_influence_reaction_a(double span, double load_x, double *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_reaction_b(double span, double load_x, double *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_shear(double span, double section, double load_x, double *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_moment(double span, double section, double load_x, double *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_reaction_a_f32(float span, float load_x, float *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_reaction_b_f32(float span, float load_x, float *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_shear_f32(float span, float section, float load_x, float *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_moment_f32(float span, float section, float load_x, float *out, rm_beams_error_detail *detail);

/* General stiffness method, 1 to 16 spans; `supports` has n + 1 node codes. The prototypes use two
   lines on purpose: the MATLAB generator binds only one-line prototypes and has no stiffness yet. */
int32_t rm_beams_stiffness_solve(const rm_beams_stiffness_span *spans, size_t n, const uint32_t *supports,
    size_t support_count, rm_beams_span_solution *out, rm_beams_error_detail *detail);
int32_t rm_beams_stiffness_at(const rm_beams_stiffness_span *spans, size_t n, const uint32_t *supports,
    size_t support_count, size_t span, double x, rm_beams_response *out, rm_beams_error_detail *detail);
int32_t rm_beams_stiffness_solve_f32(const rm_beams_stiffness_span_f32 *spans, size_t n, const uint32_t *supports,
    size_t support_count, rm_beams_span_solution_f32 *out, rm_beams_error_detail *detail);
int32_t rm_beams_stiffness_at_f32(const rm_beams_stiffness_span_f32 *spans, size_t n, const uint32_t *supports,
    size_t support_count, size_t span, float x, rm_beams_response_f32 *out, rm_beams_error_detail *detail);

/* Moving loads. */
int32_t rm_beams_moving_max_moment_at(double span, double section, const double *axles, size_t axle_count, const double *spacings, size_t spacing_count, rm_beams_moving_moment *out, rm_beams_error_detail *detail);
int32_t rm_beams_moving_max_moment(double span, const double *axles, size_t axle_count, const double *spacings, size_t spacing_count, rm_beams_moving_moment *out, rm_beams_error_detail *detail);
int32_t rm_beams_moving_max_moment_at_f32(float span, float section, const float *axles, size_t axle_count, const float *spacings, size_t spacing_count, rm_beams_moving_moment_f32 *out, rm_beams_error_detail *detail);
int32_t rm_beams_moving_max_moment_f32(float span, const float *axles, size_t axle_count, const float *spacings, size_t spacing_count, rm_beams_moving_moment_f32 *out, rm_beams_error_detail *detail);

/* Continuous beam. */
int32_t rm_beams_continuous_span_ends(const rm_beams_span_load *spans, size_t n, rm_beams_span_ends *out, rm_beams_error_detail *detail);
int32_t rm_beams_continuous_at(const rm_beams_span_load *spans, size_t n, size_t span, double x, double e, double i, rm_beams_response *out, rm_beams_error_detail *detail);
int32_t rm_beams_continuous_span_ends_f32(const rm_beams_span_load_f32 *spans, size_t n, rm_beams_span_ends_f32 *out, rm_beams_error_detail *detail);
int32_t rm_beams_continuous_at_f32(const rm_beams_span_load_f32 *spans, size_t n, size_t span, float x, float e, float i, rm_beams_response_f32 *out, rm_beams_error_detail *detail);

/* Additional influence and continuous functions; out holds n extremes. */
int32_t rm_beams_influence_deflection(double span, double section, double load_x, double e, double i, double *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_slope(double span, double section, double load_x, double e, double i, double *out, rm_beams_error_detail *detail);
int32_t rm_beams_continuous_extremes(const rm_beams_span_load *spans, size_t n, double e, double i, rm_beams_extremes_t *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_deflection_f32(float span, float section, float load_x, float e, float i, float *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_slope_f32(float span, float section, float load_x, float e, float i, float *out, rm_beams_error_detail *detail);
int32_t rm_beams_continuous_extremes_f32(const rm_beams_span_load_f32 *spans, size_t n, float e, float i, rm_beams_extremes_f32_t *out, rm_beams_error_detail *detail);

/* Whole beam check: reactions, largest shear, extremes, stress and span ratio in one call.
   case_kind is RM_BEAMS_CASE_*; a is the force position (ignored for a uniform case); load is p or w. */
int32_t rm_beams_beam_check(double length, int32_t case_kind, double a, double load, double e, double i, double extreme_fibre, rm_beams_beam_check_t *out, rm_beams_error_detail *detail);
int32_t rm_beams_beam_check_f32(float length, int32_t case_kind, float a, float load, float e, float i, float extreme_fibre, rm_beams_beam_check_f32_t *out, rm_beams_error_detail *detail);

/* Records and names. */
int32_t rm_beams_error_kind(int32_t code);
const char *rm_beams_error_kind_name(int32_t code);
const char *rm_beams_status_name(int32_t status);
const char *rm_beams_kind_name(uint32_t kind);
const char *rm_beams_version(void);

/* @generated number forms: tools/gen_c_number_forms.py */
typedef struct rm_ratio { int64_t num; int64_t den; } rm_ratio;
int32_t rm_beams_influence_reaction_a_ratio(rm_ratio span, rm_ratio load_x, double *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_reaction_a_i64(int64_t span, int64_t load_x, double *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_reaction_b_ratio(rm_ratio span, rm_ratio load_x, double *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_reaction_b_i64(int64_t span, int64_t load_x, double *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_shear_ratio(rm_ratio span, rm_ratio section, rm_ratio load_x, double *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_shear_i64(int64_t span, int64_t section, int64_t load_x, double *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_moment_ratio(rm_ratio span, rm_ratio section, rm_ratio load_x, double *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_moment_i64(int64_t span, int64_t section, int64_t load_x, double *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_deflection_ratio(rm_ratio span, rm_ratio section, rm_ratio load_x, rm_ratio e, rm_ratio i, double *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_deflection_i64(int64_t span, int64_t section, int64_t load_x, int64_t e, int64_t i, double *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_slope_ratio(rm_ratio span, rm_ratio section, rm_ratio load_x, rm_ratio e, rm_ratio i, double *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_slope_i64(int64_t span, int64_t section, int64_t load_x, int64_t e, int64_t i, double *out, rm_beams_error_detail *detail);
/* end generated number forms */

#ifdef __cplusplus
}
#endif

#endif /* RICEMATH_BEAMS_H */
