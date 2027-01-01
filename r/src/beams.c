/* .Call wrappers of the C library of ricemath-beams (capi/include/ricemath_beams.h). */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <stdint.h>
#include <stddef.h>
#include "ricemath_beams.h"
#include "ricemath_beams_uncertain.h"

/* Raise an R error from a status code and its detail. The process does not stop. */
static void fail(int32_t code, const rm_beams_error_detail *d)
{
    char field[33];
    char reason[129];
    int k;
    for (k = 0; k < 32 && d->field[k] != '\0'; k++) { field[k] = d->field[k]; }
    field[k] = '\0';
    for (k = 0; k < 128 && d->reason[k] != '\0'; k++) { reason[k] = d->reason[k]; }
    reason[k] = '\0';
    Rf_error("%s (status %d, argument '%s'): %s", rm_beams_error_kind_name(code), (int)code, field, reason);
}

#define CHECK(call, detail) do { int32_t rc_ = (call); if (rc_ != 0) { fail(rc_, &(detail)); } } while (0)

static SEXP vec4(double a, double b, double c, double d)
{
    SEXP r = PROTECT(Rf_allocVector(REALSXP, 4));
    REAL(r)[0] = a; REAL(r)[1] = b; REAL(r)[2] = c; REAL(r)[3] = d;
    UNPROTECT(1);
    return r;
}

static rm_beams_beam get_beam(SEXP kind, SEXP args)
{
    rm_beams_beam b;
    int k;
    if (Rf_length(args) != 4) { Rf_error("args must have 4 numbers"); }
    b.kind = (uint32_t)Rf_asInteger(kind);
    for (k = 0; k < 4; k++) { b.args[k] = REAL(args)[k]; }
    return b;
}

static rm_beams_load *get_loads(SEXP lk, SEXP la, size_t *count)
{
    R_xlen_t n = Rf_xlength(lk);
    rm_beams_load *loads = NULL;
    R_xlen_t j;
    int k;
    if (Rf_xlength(la) != 4 * n) { Rf_error("load arguments must have 4 numbers per load"); }
    if (n > 0) { loads = (rm_beams_load *)R_alloc((size_t)n, sizeof(rm_beams_load)); }
    for (j = 0; j < n; j++) {
        loads[j].kind = (uint32_t)INTEGER(lk)[j];
        for (k = 0; k < 4; k++) { loads[j].args[k] = REAL(la)[4 * j + k]; }
    }
    *count = (size_t)n;
    return loads;
}

static const double *dptr(SEXP x, size_t *n)
{
    *n = (size_t)Rf_xlength(x);
    return *n == 0 ? NULL : REAL(x);
}

SEXP C_beam_check(SEXP length, SEXP kind, SEXP a, SEXP load, SEXP e, SEXP i, SEXP fibre)
{
    rm_beams_beam_check_t o;
    rm_beams_error_detail d;
    SEXP result;
    CHECK(rm_beams_beam_check(Rf_asReal(length), Rf_asInteger(kind), Rf_asReal(a),
          Rf_asReal(load), Rf_asReal(e), Rf_asReal(i), Rf_asReal(fibre), &o, &d), d);
    result = PROTECT(Rf_allocVector(REALSXP, 12));
    REAL(result)[0] = o.force_a; REAL(result)[1] = o.force_b;
    REAL(result)[2] = o.moment_a; REAL(result)[3] = o.moment_b;
    REAL(result)[4] = o.largest_shear; REAL(result)[5] = o.moment_value;
    REAL(result)[6] = o.moment_x; REAL(result)[7] = o.deflection_value;
    REAL(result)[8] = o.deflection_x; REAL(result)[9] = o.stress;
    REAL(result)[10] = o.has_span_ratio ? o.span_ratio : NA_REAL;
    REAL(result)[11] = o.has_span_ratio;
    UNPROTECT(1);
    return result;
}

SEXP C_reactions(SEXP kind, SEXP args)
{
    rm_beams_beam b = get_beam(kind, args);
    rm_beams_reactions_t o;
    rm_beams_error_detail d;
    CHECK(rm_beams_reactions(&b, &o, &d), d);
    return vec4(o.force_a, o.force_b, o.moment_a, o.moment_b);
}

SEXP C_at(SEXP kind, SEXP args, SEXP x, SEXP e, SEXP i)
{
    rm_beams_beam b = get_beam(kind, args);
    rm_beams_response o;
    rm_beams_error_detail d;
    CHECK(rm_beams_at(&b, Rf_asReal(x), Rf_asReal(e), Rf_asReal(i), &o, &d), d);
    return vec4(o.shear, o.moment, o.slope, o.deflection);
}

SEXP C_extremes(SEXP kind, SEXP args, SEXP e, SEXP i)
{
    rm_beams_beam b = get_beam(kind, args);
    rm_beams_extremes_t o;
    rm_beams_error_detail d;
    CHECK(rm_beams_extremes(&b, Rf_asReal(e), Rf_asReal(i), &o, &d), d);
    return vec4(o.moment_value, o.moment_x, o.deflection_value, o.deflection_x);
}

SEXP C_search_extremes(SEXP kind, SEXP args, SEXP e, SEXP i, SEXP couples)
{
    rm_beams_beam b = get_beam(kind, args);
    rm_beams_extremes_t o;
    rm_beams_error_detail d;
    size_t n;
    const double *c = dptr(couples, &n);
    CHECK(rm_beams_search_extremes(&b, Rf_asReal(e), Rf_asReal(i), c, n, &o, &d), d);
    return vec4(o.moment_value, o.moment_x, o.deflection_value, o.deflection_x);
}

static rm_beams_loaded_beam get_loaded(SEXP length, SEXP supports, SEXP lk, SEXP la)
{
    rm_beams_loaded_beam b;
    b.length = Rf_asReal(length);
    b.supports = (uint32_t)Rf_asInteger(supports);
    b.loads = get_loads(lk, la, &b.count);
    return b;
}

SEXP C_loaded_reactions(SEXP length, SEXP supports, SEXP lk, SEXP la)
{
    rm_beams_loaded_beam b = get_loaded(length, supports, lk, la);
    rm_beams_reactions_t o;
    rm_beams_error_detail d;
    CHECK(rm_beams_loaded_reactions(&b, &o, &d), d);
    return vec4(o.force_a, o.force_b, o.moment_a, o.moment_b);
}

SEXP C_loaded_at(SEXP length, SEXP supports, SEXP lk, SEXP la, SEXP x, SEXP e, SEXP i)
{
    rm_beams_loaded_beam b = get_loaded(length, supports, lk, la);
    rm_beams_response o;
    rm_beams_error_detail d;
    CHECK(rm_beams_loaded_at(&b, Rf_asReal(x), Rf_asReal(e), Rf_asReal(i), &o, &d), d);
    return vec4(o.shear, o.moment, o.slope, o.deflection);
}

SEXP C_loaded_extremes(SEXP length, SEXP supports, SEXP lk, SEXP la, SEXP e, SEXP i)
{
    rm_beams_loaded_beam b = get_loaded(length, supports, lk, la);
    rm_beams_extremes_t o;
    rm_beams_error_detail d;
    CHECK(rm_beams_loaded_extremes(&b, Rf_asReal(e), Rf_asReal(i), &o, &d), d);
    return vec4(o.moment_value, o.moment_x, o.deflection_value, o.deflection_x);
}

/* which: 0 reaction_a, 1 reaction_b, 2 shear, 3 moment, 4 deflection, 5 slope */
SEXP C_influence(SEXP which, SEXP span, SEXP section, SEXP load_x, SEXP e, SEXP i)
{
    double o = 0.0;
    double s = Rf_asReal(span);
    double c = Rf_asReal(section);
    double x = Rf_asReal(load_x);
    rm_beams_error_detail d;
    switch (Rf_asInteger(which)) {
    case 0: CHECK(rm_beams_influence_reaction_a(s, x, &o, &d), d); break;
    case 1: CHECK(rm_beams_influence_reaction_b(s, x, &o, &d), d); break;
    case 2: CHECK(rm_beams_influence_shear(s, c, x, &o, &d), d); break;
    case 3: CHECK(rm_beams_influence_moment(s, c, x, &o, &d), d); break;
    case 4: CHECK(rm_beams_influence_deflection(s, c, x, Rf_asReal(e), Rf_asReal(i), &o, &d), d); break;
    default: CHECK(rm_beams_influence_slope(s, c, x, Rf_asReal(e), Rf_asReal(i), &o, &d), d); break;
    }
    return Rf_ScalarReal(o);
}

SEXP C_moving(SEXP span, SEXP section, SEXP axles, SEXP spacings)
{
    rm_beams_moving_moment o;
    rm_beams_error_detail d;
    size_t na;
    size_t ns;
    const double *a = dptr(axles, &na);
    const double *s = dptr(spacings, &ns);
    SEXP r;
    if (Rf_xlength(section) == 0) {
        CHECK(rm_beams_moving_max_moment(Rf_asReal(span), a, na, s, ns, &o, &d), d);
    } else {
        CHECK(rm_beams_moving_max_moment_at(Rf_asReal(span), Rf_asReal(section), a, na, s, ns, &o, &d), d);
    }
    r = PROTECT(Rf_allocVector(REALSXP, 3));
    REAL(r)[0] = o.value; REAL(r)[1] = o.section; REAL(r)[2] = o.front;
    UNPROTECT(1);
    return r;
}

/* spans: flat numbers, 4 per span (length, w, p, a) */
static const rm_beams_span_load *get_spans(SEXP spans, size_t *n)
{
    R_xlen_t len = Rf_xlength(spans);
    if (len % 4 != 0) { Rf_error("spans must have 4 numbers per span"); }
    *n = (size_t)(len / 4);
    return *n == 0 ? NULL : (const rm_beams_span_load *)REAL(spans);
}

SEXP C_continuous_span_ends(SEXP spans)
{
    size_t n;
    const rm_beams_span_load *s = get_spans(spans, &n);
    size_t k;
    rm_beams_error_detail d;
    rm_beams_span_ends *o = (rm_beams_span_ends *)R_alloc(n > 0 ? n : 1, sizeof(rm_beams_span_ends));
    SEXP r;
    CHECK(rm_beams_continuous_span_ends(s, n, o, &d), d);
    r = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)(4 * n)));
    for (k = 0; k < n; k++) {
        REAL(r)[4 * k] = o[k].moment_left; REAL(r)[4 * k + 1] = o[k].moment_right;
        REAL(r)[4 * k + 2] = o[k].shear_left; REAL(r)[4 * k + 3] = o[k].shear_right;
    }
    UNPROTECT(1);
    return r;
}

SEXP C_continuous_at(SEXP spans, SEXP span, SEXP x, SEXP e, SEXP i)
{
    size_t n;
    const rm_beams_span_load *s = get_spans(spans, &n);
    rm_beams_response o;
    rm_beams_error_detail d;
    int idx = Rf_asInteger(span);
    if (idx < 0) { Rf_error("span must be 0 or more"); }
    CHECK(rm_beams_continuous_at(s, n, (size_t)idx, Rf_asReal(x), Rf_asReal(e), Rf_asReal(i), &o, &d), d);
    return vec4(o.shear, o.moment, o.slope, o.deflection);
}

SEXP C_continuous_extremes(SEXP spans, SEXP e, SEXP i)
{
    size_t n;
    const rm_beams_span_load *s = get_spans(spans, &n);
    size_t k;
    rm_beams_error_detail d;
    rm_beams_extremes_t *o = (rm_beams_extremes_t *)R_alloc(n > 0 ? n : 1, sizeof(rm_beams_extremes_t));
    SEXP r;
    CHECK(rm_beams_continuous_extremes(s, n, Rf_asReal(e), Rf_asReal(i), o, &d), d);
    r = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)(4 * n)));
    for (k = 0; k < n; k++) {
        REAL(r)[4 * k] = o[k].moment_value; REAL(r)[4 * k + 1] = o[k].moment_x;
        REAL(r)[4 * k + 2] = o[k].deflection_value; REAL(r)[4 * k + 3] = o[k].deflection_x;
    }
    UNPROTECT(1);
    return r;
}

/* Stiffness method. spans: list of list(length, e, i, kinds, args). */
static rm_beams_stiffness_span *get_stiff(SEXP spans, size_t *n)
{
    R_xlen_t len = Rf_xlength(spans);
    rm_beams_stiffness_span *out;
    R_xlen_t j;
    if (len == 0) { Rf_error("at least one span is needed"); }
    out = (rm_beams_stiffness_span *)R_alloc((size_t)len, sizeof(rm_beams_stiffness_span));
    for (j = 0; j < len; j++) {
        SEXP sp = VECTOR_ELT(spans, j);
        out[j].length = Rf_asReal(VECTOR_ELT(sp, 0));
        out[j].e = Rf_asReal(VECTOR_ELT(sp, 1));
        out[j].i = Rf_asReal(VECTOR_ELT(sp, 2));
        out[j].loads = get_loads(VECTOR_ELT(sp, 3), VECTOR_ELT(sp, 4), &out[j].count);
    }
    *n = (size_t)len;
    return out;
}

static const uint32_t *get_nodes(SEXP supports, size_t *n)
{
    R_xlen_t len = Rf_xlength(supports);
    uint32_t *s = (uint32_t *)R_alloc(len > 0 ? (size_t)len : 1, sizeof(uint32_t));
    R_xlen_t j;
    for (j = 0; j < len; j++) { s[j] = (uint32_t)INTEGER(supports)[j]; }
    *n = (size_t)len;
    return s;
}

SEXP C_stiffness_solve(SEXP spans, SEXP supports)
{
    size_t n;
    size_t sc;
    rm_beams_stiffness_span *s = get_stiff(spans, &n);
    const uint32_t *nodes = get_nodes(supports, &sc);
    rm_beams_span_solution o;
    rm_beams_error_detail d;
    SEXP r;
    CHECK(rm_beams_stiffness_solve(s, n, nodes, sc, &o, &d), d);
    r = PROTECT(Rf_allocVector(REALSXP, 8));
    REAL(r)[0] = o.force_a; REAL(r)[1] = o.force_b; REAL(r)[2] = o.moment_a; REAL(r)[3] = o.moment_b;
    REAL(r)[4] = o.deflection_a; REAL(r)[5] = o.slope_a; REAL(r)[6] = o.deflection_b; REAL(r)[7] = o.slope_b;
    UNPROTECT(1);
    return r;
}

SEXP C_stiffness_at(SEXP spans, SEXP supports, SEXP span, SEXP x)
{
    size_t n;
    size_t sc;
    rm_beams_stiffness_span *s = get_stiff(spans, &n);
    const uint32_t *nodes = get_nodes(supports, &sc);
    rm_beams_response o;
    rm_beams_error_detail d;
    int idx = Rf_asInteger(span);
    if (idx < 0) { Rf_error("span must be 0 or more"); }
    CHECK(rm_beams_stiffness_at(s, n, nodes, sc, (size_t)idx, Rf_asReal(x), &o, &d), d);
    return vec4(o.shear, o.moment, o.slope, o.deflection);
}

SEXP C_version(void)
{
    return Rf_mkString(rm_beams_version());
}

/* Flat propagation arrays are sized in R from the public argument order. */
SEXP C_propagate(SEXP operation, SEXP kind, SEXP values, SEXP deviations, SEXP correlation)
{
    int op = Rf_asInteger(operation);
    int n = Rf_length(values);
    int count = op < 3 ? 4 : 1;
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 3));
    SEXP value = PROTECT(Rf_allocVector(REALSXP, count));
    SEXP note = PROTECT(Rf_allocVector(INTSXP, count));
    SEXP gradient = PROTECT(Rf_allocVector(REALSXP, count * n));
    double std[4];
    const double *v = REAL(values), *u = REAL(deviations), *c = REAL(correlation);
    double *y = REAL(value), *g = REAL(gradient);
    int32_t notes[4];
    rm_beams_error_detail d;
    int32_t code;
    int k;
    uint32_t b = (uint32_t)Rf_asInteger(kind);
    if (Rf_length(deviations) != n || Rf_length(correlation) != n * n || n < 2 || n > 6) {
        Rf_error("invalid propagation array dimensions");
    }
    {
        int expected = op < 3 ? ((b == 0 || b == 5 || b == 6) ? 3 : 2) : (op < 5 ? 2 : (op < 7 ? 3 : 5));
        if (op == 1) expected += 3;
        if (op == 2) expected += 2;
        if (n != expected) Rf_error("propagation inputs do not match the operation");
    }
    switch (op) {
    case 0: code = rm_beams_reactions_propagate(b, v, u, c, y, std, notes, g, &d); break;
    case 1: code = rm_beams_at_propagate(b, v, u, c, y, std, notes, g, &d); break;
    case 2: code = rm_beams_extremes_propagate(b, v, u, c, y, std, notes, g, &d); break;
    case 3: code = rm_beams_influence_reaction_a_propagate(v, u, c, y, std, notes, g, &d); break;
    case 4: code = rm_beams_influence_reaction_b_propagate(v, u, c, y, std, notes, g, &d); break;
    case 5: code = rm_beams_influence_shear_propagate(v, u, c, y, std, notes, g, &d); break;
    case 6: code = rm_beams_influence_moment_propagate(v, u, c, y, std, notes, g, &d); break;
    case 7: code = rm_beams_influence_deflection_propagate(v, u, c, y, std, notes, g, &d); break;
    case 8: code = rm_beams_influence_slope_propagate(v, u, c, y, std, notes, g, &d); break;
    default: Rf_error("unknown propagation operation");
    }
    if (code != 0) fail(code, &d);
    for (k = 0; k < count; k++) INTEGER(note)[k] = notes[k];
    SET_VECTOR_ELT(result, 0, value);
    SET_VECTOR_ELT(result, 1, note);
    SET_VECTOR_ELT(result, 2, gradient);
    UNPROTECT(4);
    return result;
}

static const R_CallMethodDef calls[] = {
    {"C_beam_check", (DL_FUNC)&C_beam_check, 7},
    {"C_propagate", (DL_FUNC)&C_propagate, 5},
    {"C_reactions", (DL_FUNC)&C_reactions, 2},
    {"C_at", (DL_FUNC)&C_at, 5},
    {"C_extremes", (DL_FUNC)&C_extremes, 4},
    {"C_search_extremes", (DL_FUNC)&C_search_extremes, 5},
    {"C_loaded_reactions", (DL_FUNC)&C_loaded_reactions, 4},
    {"C_loaded_at", (DL_FUNC)&C_loaded_at, 7},
    {"C_loaded_extremes", (DL_FUNC)&C_loaded_extremes, 6},
    {"C_influence", (DL_FUNC)&C_influence, 6},
    {"C_moving", (DL_FUNC)&C_moving, 4},
    {"C_continuous_span_ends", (DL_FUNC)&C_continuous_span_ends, 1},
    {"C_continuous_at", (DL_FUNC)&C_continuous_at, 5},
    {"C_continuous_extremes", (DL_FUNC)&C_continuous_extremes, 3},
    {"C_stiffness_solve", (DL_FUNC)&C_stiffness_solve, 2},
    {"C_stiffness_at", (DL_FUNC)&C_stiffness_at, 4},
    {"C_version", (DL_FUNC)&C_version, 0},
    {NULL, NULL, 0}};

void R_init_ricemathbeams(DllInfo *dll)
{
    R_registerRoutines(dll, NULL, calls, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
