/* Written by tools/matlab/gen_mex.py from capi/include/ricemath_beams.h. Do not edit. */

static int32_t call64_influence_deflection(const double *a, double *o, rm_beams_error_detail *d) {
    double r = 0;
    int32_t rc = rm_beams_influence_deflection(a[0], a[1], a[2], a[3], a[4], &r, d);
    if (rc == 0) {
        o[0] = (double)r;
    }
    return rc;
}

static int32_t call32_influence_deflection(const double *a, double *o, rm_beams_error_detail *d) {
    float r = 0;
    int32_t rc = rm_beams_influence_deflection_f32((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], &r, d);
    if (rc == 0) {
        o[0] = (double)r;
    }
    return rc;
}

static int32_t call64_influence_moment(const double *a, double *o, rm_beams_error_detail *d) {
    double r = 0;
    int32_t rc = rm_beams_influence_moment(a[0], a[1], a[2], &r, d);
    if (rc == 0) {
        o[0] = (double)r;
    }
    return rc;
}

static int32_t call32_influence_moment(const double *a, double *o, rm_beams_error_detail *d) {
    float r = 0;
    int32_t rc = rm_beams_influence_moment_f32((float)a[0], (float)a[1], (float)a[2], &r, d);
    if (rc == 0) {
        o[0] = (double)r;
    }
    return rc;
}

static int32_t call64_influence_reaction_a(const double *a, double *o, rm_beams_error_detail *d) {
    double r = 0;
    int32_t rc = rm_beams_influence_reaction_a(a[0], a[1], &r, d);
    if (rc == 0) {
        o[0] = (double)r;
    }
    return rc;
}

static int32_t call32_influence_reaction_a(const double *a, double *o, rm_beams_error_detail *d) {
    float r = 0;
    int32_t rc = rm_beams_influence_reaction_a_f32((float)a[0], (float)a[1], &r, d);
    if (rc == 0) {
        o[0] = (double)r;
    }
    return rc;
}

static int32_t call64_influence_reaction_b(const double *a, double *o, rm_beams_error_detail *d) {
    double r = 0;
    int32_t rc = rm_beams_influence_reaction_b(a[0], a[1], &r, d);
    if (rc == 0) {
        o[0] = (double)r;
    }
    return rc;
}

static int32_t call32_influence_reaction_b(const double *a, double *o, rm_beams_error_detail *d) {
    float r = 0;
    int32_t rc = rm_beams_influence_reaction_b_f32((float)a[0], (float)a[1], &r, d);
    if (rc == 0) {
        o[0] = (double)r;
    }
    return rc;
}

static int32_t call64_influence_shear(const double *a, double *o, rm_beams_error_detail *d) {
    double r = 0;
    int32_t rc = rm_beams_influence_shear(a[0], a[1], a[2], &r, d);
    if (rc == 0) {
        o[0] = (double)r;
    }
    return rc;
}

static int32_t call32_influence_shear(const double *a, double *o, rm_beams_error_detail *d) {
    float r = 0;
    int32_t rc = rm_beams_influence_shear_f32((float)a[0], (float)a[1], (float)a[2], &r, d);
    if (rc == 0) {
        o[0] = (double)r;
    }
    return rc;
}

static int32_t call64_influence_slope(const double *a, double *o, rm_beams_error_detail *d) {
    double r = 0;
    int32_t rc = rm_beams_influence_slope(a[0], a[1], a[2], a[3], a[4], &r, d);
    if (rc == 0) {
        o[0] = (double)r;
    }
    return rc;
}

static int32_t call32_influence_slope(const double *a, double *o, rm_beams_error_detail *d) {
    float r = 0;
    int32_t rc = rm_beams_influence_slope_f32((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], &r, d);
    if (rc == 0) {
        o[0] = (double)r;
    }
    return rc;
}

static const rm_mex_entry rm_mex_table[] = {
    {"influence_deflection", 5, 0, {0}, call64_influence_deflection, call32_influence_deflection},
    {"influence_moment", 3, 0, {0}, call64_influence_moment, call32_influence_moment},
    {"influence_reaction_a", 2, 0, {0}, call64_influence_reaction_a, call32_influence_reaction_a},
    {"influence_reaction_b", 2, 0, {0}, call64_influence_reaction_b, call32_influence_reaction_b},
    {"influence_shear", 3, 0, {0}, call64_influence_shear, call32_influence_shear},
    {"influence_slope", 5, 0, {0}, call64_influence_slope, call32_influence_slope},
};
