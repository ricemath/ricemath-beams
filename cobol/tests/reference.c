/* C results for the header functions that have no fixture rows.
   The COBOL test calls these and calls the same library functions itself. */
#include "ricemath_beams.h"

#include <stddef.h>
#include <stdint.h>

/* Prototypes: COBOL calls these helpers, no header declares them. */
void ref_sizes(size_t *out);
int32_t ref_influence_deflection(double *out);
int32_t ref_influence_deflection_f32(float *out);
int32_t ref_influence_slope(double *out);
int32_t ref_influence_slope_f32(float *out);
int32_t ref_continuous_extremes(rm_beams_extremes_t *out);
int32_t ref_continuous_extremes_f32(rm_beams_extremes_f32_t *out);
int32_t ref_search_extremes(rm_beams_extremes_t *out);
int32_t ref_search_extremes_f32(rm_beams_extremes_f32_t *out);
int32_t ref_stiffness(rm_beams_span_solution *solution, rm_beams_response *response);
int32_t ref_stiffness_f32(rm_beams_span_solution_f32 *solution, rm_beams_response_f32 *response);

void ref_sizes(size_t *out) {
    out[0] = sizeof(rm_beams_error_detail);
    out[1] = sizeof(rm_beams_beam);
    out[2] = sizeof(rm_beams_beam_f32);
    out[3] = sizeof(rm_beams_reactions_t);
    out[4] = sizeof(rm_beams_reactions_f32_t);
    out[5] = sizeof(rm_beams_response);
    out[6] = sizeof(rm_beams_response_f32);
    out[7] = sizeof(rm_beams_extremes_t);
    out[8] = sizeof(rm_beams_extremes_f32_t);
    out[9] = sizeof(rm_beams_load);
    out[10] = sizeof(rm_beams_load_f32);
    out[11] = sizeof(rm_beams_loaded_beam);
    out[12] = sizeof(rm_beams_loaded_beam_f32);
    out[13] = sizeof(rm_beams_moving_moment);
    out[14] = sizeof(rm_beams_moving_moment_f32);
    out[15] = sizeof(rm_beams_span_load);
    out[16] = sizeof(rm_beams_span_load_f32);
    out[17] = sizeof(rm_beams_span_ends);
    out[18] = sizeof(rm_beams_span_ends_f32);
    out[19] = sizeof(rm_beams_stiffness_span);
    out[20] = sizeof(rm_beams_stiffness_span_f32);
    out[21] = sizeof(rm_beams_span_solution);
    out[22] = sizeof(rm_beams_span_solution_f32);
}

int32_t ref_influence_deflection(double *out) {
    return rm_beams_influence_deflection(10.0, 4.0, 3.0, 200.0, 3.0, out, NULL);
}

int32_t ref_influence_deflection_f32(float *out) {
    return rm_beams_influence_deflection_f32(10.0f, 4.0f, 3.0f, 200.0f, 3.0f, out, NULL);
}

int32_t ref_influence_slope(double *out) {
    return rm_beams_influence_slope(10.0, 4.0, 3.0, 200.0, 3.0, out, NULL);
}

int32_t ref_influence_slope_f32(float *out) {
    return rm_beams_influence_slope_f32(10.0f, 4.0f, 3.0f, 200.0f, 3.0f, out, NULL);
}

int32_t ref_continuous_extremes(rm_beams_extremes_t *out) {
    const rm_beams_span_load spans[2] = {{4.0, 3.0, 0.0, 0.0}, {5.0, 2.0, 7.0, 1.5}};
    return rm_beams_continuous_extremes(spans, 2, 200.0, 3.0, out, NULL);
}

int32_t ref_continuous_extremes_f32(rm_beams_extremes_f32_t *out) {
    const rm_beams_span_load_f32 spans[2] = {{4.0f, 3.0f, 0.0f, 0.0f}, {5.0f, 2.0f, 7.0f, 1.5f}};
    return rm_beams_continuous_extremes_f32(spans, 2, 200.0f, 3.0f, out, NULL);
}

int32_t ref_search_extremes(rm_beams_extremes_t *out) {
    const rm_beams_beam beam = {RM_BEAMS_SIMPLE_COUPLE, {8.0, 3.0, 5.0, 0.0}};
    const double couples[1] = {3.0};
    return rm_beams_search_extremes(&beam, 200.0, 3.0, couples, 1, out, NULL);
}

int32_t ref_search_extremes_f32(rm_beams_extremes_f32_t *out) {
    const rm_beams_beam_f32 beam = {RM_BEAMS_SIMPLE_COUPLE, {8.0f, 3.0f, 5.0f, 0.0f}};
    const float couples[1] = {3.0f};
    return rm_beams_search_extremes_f32(&beam, 200.0f, 3.0f, couples, 1, out, NULL);
}

int32_t ref_stiffness(rm_beams_span_solution *solution, rm_beams_response *response) {
    const rm_beams_load loads[1] = {{RM_BEAMS_LOAD_POINT, {2.0, 10.0, 0.0, 0.0}}};
    const rm_beams_stiffness_span spans[2] = {
        {4.0, 200.0, 3.0, loads, 1},
        {5.0, 200.0, 2.0, loads, 1},
    };
    const uint32_t supports[3] = {RM_BEAMS_NODE_FIXED, RM_BEAMS_NODE_PINNED, RM_BEAMS_NODE_PINNED};
    int32_t status = rm_beams_stiffness_solve(spans, 2, supports, 3, solution, NULL);
    if (status != 0) {
        return status;
    }
    return rm_beams_stiffness_at(spans, 2, supports, 3, 1, 2.5, response, NULL);
}

int32_t ref_stiffness_f32(rm_beams_span_solution_f32 *solution, rm_beams_response_f32 *response) {
    const rm_beams_load_f32 loads[1] = {{RM_BEAMS_LOAD_POINT, {2.0f, 10.0f, 0.0f, 0.0f}}};
    const rm_beams_stiffness_span_f32 spans[2] = {
        {4.0f, 200.0f, 3.0f, loads, 1},
        {5.0f, 200.0f, 2.0f, loads, 1},
    };
    const uint32_t supports[3] = {RM_BEAMS_NODE_FIXED, RM_BEAMS_NODE_PINNED, RM_BEAMS_NODE_PINNED};
    int32_t status = rm_beams_stiffness_solve_f32(spans, 2, supports, 3, solution, NULL);
    if (status != 0) {
        return status;
    }
    return rm_beams_stiffness_at_f32(spans, 2, supports, 3, 1, 2.5f, response, NULL);
}
