/* Copyright (c) 2026 Kevin J. Rice. Independent C calls for functions without oracle rows. */
#include "ricemath_beams.h"
#include <inttypes.h>
#include <stdio.h>
#include <string.h>

static void value(double x) {
    uint64_t bits;
    memcpy(&bits, &x, sizeof bits);
    printf("%016" PRIx64 "\n", bits);
}
#define CHECK(expr) do { if ((expr) != 0) return 1; } while (0)
#define PRECISION(T, S) do { \
    T result; \
    rm_beams_span_load##S spans[] = {{4, 3, 0, 0}, {5, 2, 1, 2}}; \
    rm_beams_extremes##S##_t out[2]; \
    CHECK(rm_beams_influence_deflection##S(10, (T)2.5, 4, 2, 3, &result, NULL)); value(result); \
    CHECK(rm_beams_influence_slope##S(10, (T)2.5, 4, 2, 3, &result, NULL)); value(result); \
    CHECK(rm_beams_continuous_extremes##S(spans, 2, 2, 3, out, NULL)); \
    for (int k = 0; k < 2; ++k) { value(out[k].moment_value); value(out[k].moment_x); \
        value(out[k].deflection_value); value(out[k].deflection_x); } \
} while (0)
int main(void) {
    PRECISION(double, );
    PRECISION(float, _f32);
    return 0;
}
