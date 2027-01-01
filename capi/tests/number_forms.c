/* C99 verifies the by-value ratio ABI and the examples from Number types. */
#include <math.h>
#include <stdio.h>
#include "ricemath_beams.h"

int main(void)
{
    const rm_ratio span = {4, 1};
    const rm_ratio position = {2, 1};
    const rm_ratio zero_denominator = {2, 0};
    const rm_ratio large_integer = {INT64_C(9007199254740993), 1};
    rm_beams_error_detail detail;
    float single = 0.0f;
    double rounded = 0.0;
    double whole = 0.0;
    if (rm_beams_influence_reaction_a_f32(4.0f, 2.0f, &single, &detail) != 0 ||
        rm_beams_influence_reaction_a_ratio(span, position, &rounded, &detail) != 0 ||
        rm_beams_influence_reaction_a_i64(4, 2, &whole, &detail) != 0 ||
        fabs((double)single - 0.5) > 0.0 || fabs(rounded - 0.5) > 0.0 ||
        fabs(whole - 0.5) > 0.0) {
        return 1;
    }
    if (rm_beams_influence_reaction_a_ratio(span, zero_denominator, &rounded, &detail) != 513 ||
        detail.code != 513 || fabs(rounded - 0.5) > 0.0 ||
        rm_beams_influence_reaction_a_ratio(large_integer, position, &rounded, &detail) != 257 ||
        rm_beams_influence_reaction_a_i64(INT64_C(9007199254740993), 2, &whole, &detail) != 257) {
        return 1;
    }
    puts("C number forms: float 0.5, ratio 0.5, integer 0.5; invalid conversions rejected");
    return 0;
}
