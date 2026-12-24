/* Shims for COBOL. A COBOL call has no C prototype, so a BY VALUE float reaches the
   library as a double and the call fails. Each shim takes doubles, rounds them to
   float and calls the library function of the same name. Link this file with the
   program. The shims hold no state. */
#include "ricemath_beams.h"

#include <stddef.h>
#include <stdint.h>

/* Prototypes: COBOL calls these shims, no header declares them. */
int32_t rm_cob_loaded_at_f32(const rm_beams_loaded_beam_f32 *beam, double x, double e, double i,
                             rm_beams_response_f32 *out, rm_beams_error_detail *detail);
int32_t rm_cob_loaded_extremes_f32(const rm_beams_loaded_beam_f32 *beam, double e, double i,
                                   rm_beams_extremes_f32_t *out, rm_beams_error_detail *detail);
int32_t rm_cob_moving_max_moment_f32(double span, const float *axles, size_t axle_count,
                                     const float *spacings, size_t spacing_count,
                                     rm_beams_moving_moment_f32 *out,
                                     rm_beams_error_detail *detail);
int32_t rm_cob_moving_max_moment_at_f32(double span, double section, const float *axles,
                                        size_t axle_count, const float *spacings,
                                        size_t spacing_count, rm_beams_moving_moment_f32 *out,
                                        rm_beams_error_detail *detail);
int32_t rm_cob_continuous_at_f32(const rm_beams_span_load_f32 *spans, size_t n, size_t span,
                                 double x, double e, double i, rm_beams_response_f32 *out,
                                 rm_beams_error_detail *detail);

int32_t rm_cob_loaded_at_f32(const rm_beams_loaded_beam_f32 *beam, double x, double e, double i,
                             rm_beams_response_f32 *out, rm_beams_error_detail *detail) {
    return rm_beams_loaded_at_f32(beam, (float)x, (float)e, (float)i, out, detail);
}

int32_t rm_cob_loaded_extremes_f32(const rm_beams_loaded_beam_f32 *beam, double e, double i,
                                   rm_beams_extremes_f32_t *out, rm_beams_error_detail *detail) {
    return rm_beams_loaded_extremes_f32(beam, (float)e, (float)i, out, detail);
}

int32_t rm_cob_moving_max_moment_f32(double span, const float *axles, size_t axle_count,
                                     const float *spacings, size_t spacing_count,
                                     rm_beams_moving_moment_f32 *out,
                                     rm_beams_error_detail *detail) {
    return rm_beams_moving_max_moment_f32((float)span, axles, axle_count, spacings,
                                          spacing_count, out, detail);
}

int32_t rm_cob_moving_max_moment_at_f32(double span, double section, const float *axles,
                                        size_t axle_count, const float *spacings,
                                        size_t spacing_count, rm_beams_moving_moment_f32 *out,
                                        rm_beams_error_detail *detail) {
    return rm_beams_moving_max_moment_at_f32((float)span, (float)section, axles, axle_count,
                                             spacings, spacing_count, out, detail);
}

int32_t rm_cob_continuous_at_f32(const rm_beams_span_load_f32 *spans, size_t n, size_t span,
                                 double x, double e, double i, rm_beams_response_f32 *out,
                                 rm_beams_error_detail *detail) {
    return rm_beams_continuous_at_f32(spans, n, span, (float)x, (float)e, (float)i, out, detail);
}
