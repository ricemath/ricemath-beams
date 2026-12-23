/*
 * ricemath_beams_uncertain.h: optional C99 declarations for numbers with an uncertainty (written by hand).
 * It includes ricemath_beams.h, which does not change. A program that does not use uncertainty never needs it.
 *
 * Read the status AND each note: a call with a warning or with some outputs unavailable returns status 0.
 *   note 0: nothing to report.  Otherwise note = kind + 256 * (input position + 1).
 *   kind 1 near_limit: the result is valid; nominal +/- 2 standard deviations of the named input leaves its range or reaches a corner.
 *   kind 2 unavailable: value and std_dev are NaN (a jump within 2 standard deviations of the named input).
 *   rm_beams_note_text(note) gives a static text.
 * Errors: a std_dev that is negative, infinite or NaN gives kind 1 and names std_dev; a nominal value outside its
 *   range gives the plain error; an invalid corr gives kind 1 (corr); 7 unavailable (every output has a jump);
 *   8 non_finite. An error writes nothing to the outputs. rm_beams_status_name takes kind 7 and 8.
 * Output variance = sum over i, j of g[i] g[j] u[i] u[j] r[i][j]; r is the identity when corr is NULL.
 * std_dev 0 means an exact input. std_dev has the unit of its input (for a temperature, a difference).
 * Beam kinds with an uncertain form: 0, 1, 3, 5, 6, 7, 8, 10, 12, 14 (extremes: not 5). Another kind gives kind 1 (kind).
 *
 * The layout of rm_measured, rm_measured_out, their _f32 forms and of every struct below is FROZEN.
 * The guarded types are the same in every ricemath library header: two headers can be used in one program.
 */
#ifndef RICEMATH_BEAMS_UNCERTAIN_H
#define RICEMATH_BEAMS_UNCERTAIN_H

#include "ricemath_beams.h"

#ifdef __cplusplus
extern "C" {
#endif

#define RM_BEAMS_UNAVAILABLE 7
#define RM_BEAMS_NON_FINITE 8
#define RM_NOTE_NEAR_LIMIT 1
#define RM_NOTE_UNAVAILABLE 2

#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif

typedef struct rm_beams_beam_u { uint32_t kind; rm_measured args[4]; } rm_beams_beam_u;
typedef struct rm_beams_beam_f32_u { uint32_t kind; rm_measured_f32 args[4]; } rm_beams_beam_f32_u;
typedef struct rm_beams_reactions_u_t { rm_measured_out force_a, force_b, moment_a, moment_b; } rm_beams_reactions_u_t;
typedef struct rm_beams_response_u_t { rm_measured_out shear, moment, slope, deflection; } rm_beams_response_u_t;
typedef struct rm_beams_extremes_u_t { rm_measured_out moment_value, moment_x, deflection_value, deflection_x; } rm_beams_extremes_u_t;
typedef struct rm_beams_reactions_f32_u_t { rm_measured_out_f32 force_a, force_b, moment_a, moment_b; } rm_beams_reactions_f32_u_t;
typedef struct rm_beams_response_f32_u_t { rm_measured_out_f32 shear, moment, slope, deflection; } rm_beams_response_f32_u_t;
typedef struct rm_beams_extremes_f32_u_t { rm_measured_out_f32 moment_value, moment_x, deflection_value, deflection_x; } rm_beams_extremes_f32_u_t;

const char *rm_beams_note_text(int32_t note);

/* Beams, double. */
int32_t rm_beams_reactions_u(const rm_beams_beam_u *beam, rm_beams_reactions_u_t *out, rm_beams_error_detail *detail);
int32_t rm_beams_at_u(const rm_beams_beam_u *beam, rm_measured x, rm_measured e, rm_measured i, rm_beams_response_u_t *out, rm_beams_error_detail *detail);
int32_t rm_beams_extremes_u(const rm_beams_beam_u *beam, rm_measured e, rm_measured i, rm_beams_extremes_u_t *out, rm_beams_error_detail *detail);
int32_t rm_beams_reactions_propagate(uint32_t kind, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_beams_error_detail *detail);
int32_t rm_beams_at_propagate(uint32_t kind, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_beams_error_detail *detail);
int32_t rm_beams_extremes_propagate(uint32_t kind, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_beams_error_detail *detail);

/* Influence lines, double. */
int32_t rm_beams_influence_reaction_a_u(rm_measured span, rm_measured load_x, rm_measured_out *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_reaction_a_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_beams_error_detail *detail);
int32_t rm_beams_influence_reaction_b_u(rm_measured span, rm_measured load_x, rm_measured_out *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_reaction_b_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_beams_error_detail *detail);
int32_t rm_beams_influence_shear_u(rm_measured span, rm_measured section, rm_measured load_x, rm_measured_out *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_shear_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_beams_error_detail *detail);
int32_t rm_beams_influence_moment_u(rm_measured span, rm_measured section, rm_measured load_x, rm_measured_out *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_moment_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_beams_error_detail *detail);
int32_t rm_beams_influence_deflection_u(rm_measured span, rm_measured section, rm_measured load_x, rm_measured e, rm_measured i, rm_measured_out *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_deflection_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_beams_error_detail *detail);
int32_t rm_beams_influence_slope_u(rm_measured span, rm_measured section, rm_measured load_x, rm_measured e, rm_measured i, rm_measured_out *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_slope_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_beams_error_detail *detail);

/* Beams, float. */
int32_t rm_beams_reactions_f32_u(const rm_beams_beam_f32_u *beam, rm_beams_reactions_f32_u_t *out, rm_beams_error_detail *detail);
int32_t rm_beams_at_f32_u(const rm_beams_beam_f32_u *beam, rm_measured_f32 x, rm_measured_f32 e, rm_measured_f32 i, rm_beams_response_f32_u_t *out, rm_beams_error_detail *detail);
int32_t rm_beams_extremes_f32_u(const rm_beams_beam_f32_u *beam, rm_measured_f32 e, rm_measured_f32 i, rm_beams_extremes_f32_u_t *out, rm_beams_error_detail *detail);
int32_t rm_beams_reactions_f32_propagate(uint32_t kind, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_beams_error_detail *detail);
int32_t rm_beams_at_f32_propagate(uint32_t kind, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_beams_error_detail *detail);
int32_t rm_beams_extremes_f32_propagate(uint32_t kind, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_beams_error_detail *detail);

/* Influence lines, float. */
int32_t rm_beams_influence_reaction_a_f32_u(rm_measured_f32 span, rm_measured_f32 load_x, rm_measured_out_f32 *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_reaction_a_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_beams_error_detail *detail);
int32_t rm_beams_influence_reaction_b_f32_u(rm_measured_f32 span, rm_measured_f32 load_x, rm_measured_out_f32 *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_reaction_b_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_beams_error_detail *detail);
int32_t rm_beams_influence_shear_f32_u(rm_measured_f32 span, rm_measured_f32 section, rm_measured_f32 load_x, rm_measured_out_f32 *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_shear_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_beams_error_detail *detail);
int32_t rm_beams_influence_moment_f32_u(rm_measured_f32 span, rm_measured_f32 section, rm_measured_f32 load_x, rm_measured_out_f32 *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_moment_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_beams_error_detail *detail);
int32_t rm_beams_influence_deflection_f32_u(rm_measured_f32 span, rm_measured_f32 section, rm_measured_f32 load_x, rm_measured_f32 e, rm_measured_f32 i, rm_measured_out_f32 *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_deflection_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_beams_error_detail *detail);
int32_t rm_beams_influence_slope_f32_u(rm_measured_f32 span, rm_measured_f32 section, rm_measured_f32 load_x, rm_measured_f32 e, rm_measured_f32 i, rm_measured_out_f32 *out, rm_beams_error_detail *detail);
int32_t rm_beams_influence_slope_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_beams_error_detail *detail);

#ifdef __cplusplus
}
#endif

#endif /* RICEMATH_BEAMS_UNCERTAIN_H */
