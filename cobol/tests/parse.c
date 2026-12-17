/* Test helpers for the COBOL programs. Not part of the library. */
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

void rm_cob_strtod(const char *text, double *out) {
    *out = strtod(text, NULL);
}

int32_t rm_cob_finite(double x) {
    return isfinite(x) ? 1 : 0;
}
