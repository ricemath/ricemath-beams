/* Example of docs/c-api.md: the gate builds it and compares its output with the document. */
#include <stdio.h>
#include "ricemath_beams.h"

int main(void)
{
    const double e = 210e6;
    const double i = 8.0e-5;
    const rm_beams_beam uniform = {RM_BEAMS_SIMPLE_UNIFORM, {6.0, 10.0, 0.0, 0.0}};
    const rm_beams_beam point = {RM_BEAMS_SIMPLE_POINT, {6.0, 2.0, 10.0, 0.0}};
    const rm_beams_beam bad = {RM_BEAMS_SIMPLE_POINT, {0.0, 2.0, 10.0, 0.0}};
    const rm_beams_beam_f32 point32 = {RM_BEAMS_SIMPLE_POINT, {6.0f, 2.0f, 10.0f, 0.0f}};
    const rm_beams_load loads[2] = {{RM_BEAMS_LOAD_POINT, {2.0, 10.0, 0.0, 0.0}},
                                    {RM_BEAMS_LOAD_DISTRIBUTED, {0.0, 6.0, 4.0, 4.0}}};
    const rm_beams_loaded_beam loaded = {6.0, RM_BEAMS_FIXED_FIXED, loads, 2};
    const double axles[3] = {8.0, 32.0, 32.0};
    const double spacings[2] = {14.0, 14.0};
    const rm_beams_span_load spans[2] = {{4.0, 3.0, 0.0, 0.0}, {4.0, 3.0, 0.0, 0.0}};
    rm_beams_reactions_t r = {0.0, 0.0, 0.0, 0.0};
    rm_beams_extremes_t x = {0.0, 0.0, 0.0, 0.0};
    rm_beams_response s = {0.0, 0.0, 0.0, 0.0};
    rm_beams_response_f32 s32 = {0.0f, 0.0f, 0.0f, 0.0f};
    rm_beams_moving_moment mm = {0.0, 0.0, 0.0};
    rm_beams_span_ends ends[2];
    rm_beams_error_detail d;
    int32_t bad_status = 0;
    int32_t failed = 0;

    failed |= rm_beams_reactions(&uniform, &r, NULL);
    printf("reactions %.15g %.15g\n", r.force_a, r.force_b);
    failed |= rm_beams_extremes(&uniform, e, i, &x, NULL);
    printf("extremes %.15g %.15g %.15g %.15g\n", x.moment_value, x.moment_x, x.deflection_value, x.deflection_x);
    failed |= rm_beams_at(&point, 3.0, e, i, &s, NULL);
    printf("at %.15g %.15g %.15g %.15g\n", s.shear, s.moment, s.slope, s.deflection);
    failed |= rm_beams_at_f32(&point32, 3.0f, 210e6f, 8.0e-5f, &s32, NULL);
    printf("at_f32 %.6g %.6g %.6g %.6g\n", (double)s32.shear, (double)s32.moment, (double)s32.slope, (double)s32.deflection);
    failed |= rm_beams_loaded_reactions(&loaded, &r, NULL);
    printf("loaded reactions %.15g %.15g %.15g %.15g\n", r.force_a, r.force_b, r.moment_a, r.moment_b);
    failed |= rm_beams_loaded_extremes(&loaded, e, i, &x, NULL);
    printf("loaded extremes %.15g %.15g %.15g %.15g\n", x.moment_value, x.moment_x, x.deflection_value, x.deflection_x);
    failed |= rm_beams_moving_max_moment(10.0, axles, 3, spacings, 2, &mm, NULL);
    printf("moving %.15g %.15g %.15g\n", mm.value, mm.section, mm.front);
    failed |= rm_beams_continuous_span_ends(spans, 2, ends, NULL);
    printf("span 0 ends %.15g %.15g %.15g %.15g\n", ends[0].moment_left, ends[0].moment_right, ends[0].shear_left, ends[0].shear_right);
    printf("span 1 ends %.15g %.15g %.15g %.15g\n", ends[1].moment_left, ends[1].moment_right, ends[1].shear_left, ends[1].shear_right);
    bad_status = rm_beams_reactions(&bad, &r, &d);
    printf("status %d %s\n", (int)bad_status, rm_beams_status_name(rm_beams_error_kind(bad_status)));
    printf("error code %d kind %s position %d\n", (int)bad_status,
           rm_beams_error_kind_name(bad_status), (int)((bad_status >> 8) - 1));
    printf("error detail %s: %s\n", d.field, d.reason);
    return failed != 0;
}
