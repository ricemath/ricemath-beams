/* C results for the functions that have no fixture rows. */
#include "ricemath_beams.h"

/* Prototypes: Fortran calls these helpers, no header declares them. */
int32_t ref_influence_deflection(double *out);
int32_t ref_influence_slope(double *out);
int32_t ref_continuous_extremes(rm_beams_extremes_t *out);
int32_t ref_search_extremes(rm_beams_extremes_t *out);
int32_t ref_stiffness(rm_beams_span_solution *solution, rm_beams_response *response);
void ref_sizes(size_t *out);

int32_t ref_influence_deflection(double *out) {
    return rm_beams_influence_deflection(10.0, 4.0, 3.0, 200.0, 3.0, out, NULL);
}

int32_t ref_influence_slope(double *out) {
    return rm_beams_influence_slope(10.0, 4.0, 3.0, 200.0, 3.0, out, NULL);
}

int32_t ref_continuous_extremes(rm_beams_extremes_t *out) {
    const rm_beams_span_load spans[2] = {{4.0, 3.0, 0.0, 0.0}, {5.0, 2.0, 7.0, 1.5}};
    return rm_beams_continuous_extremes(spans, 2, 200.0, 3.0, out, NULL);
}

int32_t ref_search_extremes(rm_beams_extremes_t *out) {
    const rm_beams_beam beam = {RM_BEAMS_SIMPLE_COUPLE, {8.0, 3.0, 5.0, 0.0}};
    const double couples[1] = {3.0};
    return rm_beams_search_extremes(&beam, 200.0, 3.0, couples, 1, out, NULL);
}

int32_t ref_stiffness(rm_beams_span_solution *solution, rm_beams_response *response) {
    const rm_beams_load loads[1] = {{RM_BEAMS_LOAD_POINT, {2.0, 10.0, 0.0, 0.0}}};
    const rm_beams_stiffness_span spans[2] = {{4.0, 200.0, 3.0, loads, 1}, {5.0, 200.0, 2.0, loads, 1}};
    const uint32_t supports[3] = {RM_BEAMS_NODE_FIXED, RM_BEAMS_NODE_PINNED, RM_BEAMS_NODE_PINNED};
    int32_t status = rm_beams_stiffness_solve(spans, 2, supports, 3, solution, NULL);
    if (status != 0) {
        return status;
    }
    return rm_beams_stiffness_at(spans, 2, supports, 3, 1, 2.5, response, NULL);
}

void ref_sizes(size_t *out) {
    out[0] = sizeof(rm_beams_error_detail);
    out[1] = sizeof(rm_beams_beam);
    out[2] = sizeof(rm_beams_beam_f32);
    out[3] = sizeof(rm_beams_load);
    out[4] = sizeof(rm_beams_load_f32);
    out[5] = sizeof(rm_beams_loaded_beam);
    out[6] = sizeof(rm_beams_loaded_beam_f32);
    out[7] = sizeof(rm_beams_stiffness_span);
    out[8] = sizeof(rm_beams_stiffness_span_f32);
    out[9] = sizeof(rm_beams_span_load);
}
