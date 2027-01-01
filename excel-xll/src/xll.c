#include <stddef.h>
#include <corecrt.h> // IWYU pragma: keep
#include <string.h>
#include <stdint.h>
#include "xll_abi.h"
#include "ricemath_beams.h"
#include "ricemath_beams_uncertain.h"
#include <stdio.h>
#include <math.h>
#include <float.h>
#include <minwindef.h>
#include <libloaderapi.h>

static XllCallback callback;
static _Thread_local XLOPER12 result;
static int Excel12v(int function, XLOPER12 *out, int count, XLOPER12 **args) {
    return callback(function, count, args, out);
}
static XLOPER12 *finish(int32_t code, double value) {
    const int32_t kind = rm_beams_error_kind(code);
    result.xltype = code == 0 ? xltypeNum : xltypeErr;
    if (code == 0) { result.val.num = value; }
    else { result.val.err = kind == RM_BEAMS_INVALID_INPUT || kind == RM_BEAMS_NO_VALUE ? xlerrNum : xlerrValue; }
    return &result;
}
#define TWO(name) \
    __declspec(dllexport) XLOPER12 *xll_##name(double span, double load_x); \
    XLOPER12 *xll_##name(double span, double load_x) { \
        double value = 0; const int32_t code = rm_beams_##name(span, load_x, &value, NULL); return finish(code, value); \
    }
#define THREE(name) \
    __declspec(dllexport) XLOPER12 *xll_##name(double span, double section, double load_x); \
    XLOPER12 *xll_##name(double span, double section, double load_x) { \
        double value = 0; const int32_t code = rm_beams_##name(span, section, load_x, &value, NULL); return finish(code, value); \
    }
/* Copy coerced cells before releasing Excel-owned storage. Empty multis represent empty slices. */
static int32_t numbers(XLOPER12 *input, double *out, size_t capacity, size_t *n) {
    XLOPER12 target = {.val.integer = xltypeMulti, .xltype = xltypeInt}; XLOPER12 value = {0};
    XLOPER12 *args[] = {input, &target}; *n = 0;
    const int status = Excel12v(xlCoerce, &value, 2, args);
    int32_t code = RM_BEAMS_LENGTH_MISMATCH;
    if (status == xlretSuccess && (value.xltype & ~(uint32_t)xlbitXLFree) == xltypeMulti &&
        value.val.array.rows >= 0 && value.val.array.columns >= 0) {
        const size_t count = (size_t)value.val.array.rows * (size_t)value.val.array.columns;
        if (count <= capacity && (count == 0 || value.val.array.lparray != NULL)) {
            code = 0; *n = count;
            for (size_t j = 0; j < count; ++j) {
                const XLOPER12 *cell = &value.val.array.lparray[j];
                if (cell->xltype == xltypeNum) { out[j] = cell->val.num; }
                else if (cell->xltype == xltypeInt) { out[j] = (double)cell->val.integer; }
                else { code = RM_BEAMS_INVALID_INPUT; break; }
            }
        }
    }
    if ((value.xltype & xlbitXLFree) != 0) { XLOPER12 *release[] = {&value}; (void)Excel12v(xlFree, NULL, 1, release); }
    return code;
}
static XLOPER12 *array_result(int32_t code, const void *values, size_t n) {
    static _Thread_local XLOPER12 cells[64];
    if (code != 0) { return finish(code, 0); }
    double data[64]; memcpy(data, values, n * sizeof(double));
    for (size_t j = 0; j < n; ++j) { cells[j].xltype = xltypeNum; cells[j].val.num = data[j]; }
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = 1; result.val.array.columns = (int32_t)n; return &result;
}
static int32_t spans_input(XLOPER12 *input, rm_beams_span_load *spans, size_t *n) {
    double data[64]; size_t count = 0; int32_t code = numbers(input, data, 64, &count);
    if (code != 0) { return code; }
    if (count % 4 != 0) { return RM_BEAMS_LENGTH_MISMATCH; }
    *n = count / 4;
    for (size_t j = 0; j < *n; ++j) { spans[j] = (rm_beams_span_load){data[4*j], data[4*j+1], data[4*j+2], data[4*j+3]}; }
    return 0;
}
#define FIVE(name) \
    __declspec(dllexport) XLOPER12 *xll_##name(double span, double section, double load_x, double e, double i); \
    XLOPER12 *xll_##name(double span, double section, double load_x, double e, double i) { \
        double value = 0; const int32_t code = rm_beams_##name(span, section, load_x, e, i, &value, NULL); return finish(code, value); }
#define TRAIN_INPUT \
    double av[256]; double sv[256]; size_t na = 0; size_t ns = 0; rm_beams_moving_moment out = {0}; \
    int32_t code = numbers(axles, av, 256, &na); if (code == 0) { code = numbers(spacings, sv, 256, &ns); }
#define MOVING_AT(name) \
    __declspec(dllexport) XLOPER12 *xll_##name(double span, double section, XLOPER12 *axles, XLOPER12 *spacings); \
    XLOPER12 *xll_##name(double span, double section, XLOPER12 *axles, XLOPER12 *spacings) { TRAIN_INPUT \
        if (code == 0) { code = rm_beams_##name(span, section, av, na, sv, ns, &out, NULL); } return array_result(code, &out, 3); }
#define MOVING(name) \
    __declspec(dllexport) XLOPER12 *xll_##name(double span, XLOPER12 *axles, XLOPER12 *spacings); \
    XLOPER12 *xll_##name(double span, XLOPER12 *axles, XLOPER12 *spacings) { TRAIN_INPUT \
        if (code == 0) { code = rm_beams_##name(span, av, na, sv, ns, &out, NULL); } return array_result(code, &out, 3); }
#define SEARCH(name) \
    __declspec(dllexport) XLOPER12 *xll_##name(XLOPER12 *beam, double e, double i, XLOPER12 *couples); \
    XLOPER12 *xll_##name(XLOPER12 *beam, double e, double i, XLOPER12 *couples) { \
        double b[5]; double cv[256]; size_t nb = 0; size_t nc = 0; rm_beams_extremes_t out = {0}; \
        int32_t code = numbers(beam, b, 5, &nb); \
        if (code == 0 && (nb != 5 || !(b[0] >= 0 && b[0] <= 16) || b[0] != (double)(uint32_t)b[0])) { code = RM_BEAMS_INVALID_INPUT; } \
        if (code == 0) { code = numbers(couples, cv, 256, &nc); } \
        if (code == 0) { const rm_beams_beam value = {(uint32_t)b[0], {b[1], b[2], b[3], b[4]}}; \
            code = rm_beams_##name(&value, e, i, cv, nc, &out, NULL); } return array_result(code, &out, 4); }
#define SPANS_INPUT rm_beams_span_load data[16]; size_t n = 0; int32_t code = spans_input(spans, data, &n);
#define ENDS(name) \
    __declspec(dllexport) XLOPER12 *xll_##name(XLOPER12 *spans); \
    XLOPER12 *xll_##name(XLOPER12 *spans) { SPANS_INPUT rm_beams_span_ends out[16] = {0}; \
        if (code == 0) { code = rm_beams_##name(data, n, out, NULL); } return array_result(code, out, 4*n); }
#define CONT_EXT(name) \
    __declspec(dllexport) XLOPER12 *xll_##name(XLOPER12 *spans, double e, double i); \
    XLOPER12 *xll_##name(XLOPER12 *spans, double e, double i) { SPANS_INPUT rm_beams_extremes_t out[16] = {0}; \
        if (code == 0) { code = rm_beams_##name(data, n, e, i, out, NULL); } return array_result(code, out, 4*n); }
#define CONT_AT(name) \
    __declspec(dllexport) XLOPER12 *xll_##name(XLOPER12 *spans, double span, double x, double e, double i); \
    XLOPER12 *xll_##name(XLOPER12 *spans, double span, double x, double e, double i) { SPANS_INPUT rm_beams_response out = {0}; \
        if (code == 0 && (!(span >= 0 && span <= 16) || span != (double)(size_t)span)) { code = RM_BEAMS_INVALID_INPUT; } \
        if (code == 0) { code = rm_beams_##name(data, n, (size_t)span, x, e, i, &out, NULL); } return array_result(code, &out, 4); }
static void string_value(XLOPER12 *out, XCHAR *buffer, const char *text);
/* Stiffness spans: per span length, e, i, load count, then five cells per load (kind, four arguments). */
#define STIFF_CELLS 512
#define STIFF_LOADS 100
static int count_value(double v, size_t max, size_t *out) {
    if (!(v >= 0 && v <= (double)max) || v != (double)(size_t)v) { return 0; }
    *out = (size_t)v; return 1;
}
static int32_t stiffness_input(XLOPER12 *spans_in, XLOPER12 *supports_in, rm_beams_stiffness_span *spans,
                               rm_beams_load *loads, size_t *n, uint32_t *codes, size_t *node_count) {
    double data[STIFF_CELLS]; double nodes[17]; size_t count = 0; size_t used = 0; size_t nn = 0; *n = 0; *node_count = 0;
    int32_t code = numbers(spans_in, data, STIFF_CELLS, &count);
    if (code == 0) { code = numbers(supports_in, nodes, 17, &nn); }
    if (code != 0) { return code; }
    for (size_t pos = 0; pos < count;) {
        size_t loads_here = 0;
        if (*n == 16 || count - pos < 4 || !count_value(data[pos + 3], STIFF_LOADS, &loads_here) ||
            loads_here > (count - pos - 4) / 5 || used + loads_here > STIFF_LOADS) { return RM_BEAMS_INVALID_INPUT; }
        spans[*n] = (rm_beams_stiffness_span){data[pos], data[pos + 1], data[pos + 2], &loads[used], loads_here};
        pos += 4;
        for (size_t k = 0; k < loads_here; ++k, pos += 5) {
            size_t kind = 0;
            if (!count_value(data[pos], 2, &kind)) { return RM_BEAMS_INVALID_INPUT; }
            loads[used++] = (rm_beams_load){(uint32_t)kind, {data[pos + 1], data[pos + 2], data[pos + 3], data[pos + 4]}};
        }
        ++*n;
    }
    for (size_t j = 0; j < nn; ++j) {
        size_t node = 0;
        if (!count_value(nodes[j], 2, &node)) { return RM_BEAMS_INVALID_INPUT; }
        codes[j] = (uint32_t)node;
    }
    *node_count = nn; return 0;
}
#define STIFF_INPUT rm_beams_stiffness_span data[16]; rm_beams_load loads[STIFF_LOADS]; uint32_t codes[17]; size_t n = 0; size_t nodes = 0; \
    int32_t code = stiffness_input(spans, supports, data, loads, &n, codes, &nodes);
#define STIFF(name) \
    __declspec(dllexport) XLOPER12 *xll_##name(XLOPER12 *spans, XLOPER12 *supports); \
    XLOPER12 *xll_##name(XLOPER12 *spans, XLOPER12 *supports) { STIFF_INPUT rm_beams_span_solution out[16] = {0}; \
        if (code == 0) { code = rm_beams_##name(data, n, codes, nodes, out, NULL); } return array_result(code, out, 8*n); }
#define STIFF_AT(name) \
    __declspec(dllexport) XLOPER12 *xll_##name(XLOPER12 *spans, XLOPER12 *supports, double span, double x); \
    XLOPER12 *xll_##name(XLOPER12 *spans, XLOPER12 *supports, double span, double x) { STIFF_INPUT rm_beams_response out = {0}; \
        size_t index = 0; if (code == 0 && !count_value(span, 15, &index)) { code = RM_BEAMS_INVALID_INPUT; } \
        if (code == 0) { code = rm_beams_##name(data, n, codes, nodes, index, x, &out, NULL); } return array_result(code, &out, 4); }
/* Loads of one span: one row of five cells (kind, four arguments) for each load; supports 0 to 3. */
static int32_t loaded_input(double supports, XLOPER12 *loads_in, rm_beams_load *loads, size_t *n, uint32_t *support) {
    double data[STIFF_LOADS * 5]; size_t count = 0; size_t code_value = 0; *n = 0; *support = 0;
    const int32_t code = numbers(loads_in, data, (size_t)STIFF_LOADS * 5U, &count);
    if (code != 0) { return code; }
    if (count % 5 != 0 || !count_value(supports, 3, &code_value)) { return RM_BEAMS_INVALID_INPUT; }
    for (size_t j = 0; j < count / 5; ++j) {
        size_t kind = 0;
        if (!count_value(data[5 * j], 2, &kind)) { return RM_BEAMS_INVALID_INPUT; }
        loads[j] = (rm_beams_load){(uint32_t)kind, {data[5 * j + 1], data[5 * j + 2], data[5 * j + 3], data[5 * j + 4]}};
    }
    *n = count / 5; *support = (uint32_t)code_value; return 0;
}
#define LOADED_INPUT rm_beams_load loads[STIFF_LOADS]; size_t n = 0; uint32_t support = 0; \
    int32_t code = loaded_input(supports, loads_in, loads, &n, &support); const rm_beams_loaded_beam beam = {length, support, loads, n};
#define LOADED_REACT(name) \
    __declspec(dllexport) XLOPER12 *xll_##name(double length, double supports, XLOPER12 *loads_in); \
    XLOPER12 *xll_##name(double length, double supports, XLOPER12 *loads_in) { LOADED_INPUT rm_beams_reactions_t out = {0}; \
        if (code == 0) { code = rm_beams_##name(&beam, &out, NULL); } return array_result(code, &out, 4); }
#define LOADED_AT(name) \
    __declspec(dllexport) XLOPER12 *xll_##name(double length, double supports, XLOPER12 *loads_in, double x, double e, double i); \
    XLOPER12 *xll_##name(double length, double supports, XLOPER12 *loads_in, double x, double e, double i) { LOADED_INPUT rm_beams_response out = {0}; \
        if (code == 0) { code = rm_beams_##name(&beam, x, e, i, &out, NULL); } return array_result(code, &out, 4); }
#define LOADED_EXT(name) \
    __declspec(dllexport) XLOPER12 *xll_##name(double length, double supports, XLOPER12 *loads_in, double e, double i); \
    XLOPER12 *xll_##name(double length, double supports, XLOPER12 *loads_in, double e, double i) { LOADED_INPUT rm_beams_extremes_t out = {0}; \
        if (code == 0) { code = rm_beams_##name(&beam, e, i, &out, NULL); } return array_result(code, &out, 4); }
#define BEAM_REACT(name) \
    __declspec(dllexport) XLOPER12 *xll_##name(XLOPER12 *beam); \
    XLOPER12 *xll_##name(XLOPER12 *beam) { \
        double b[5]; size_t nb = 0; rm_beams_reactions_t out = {0}; int32_t code = numbers(beam, b, 5, &nb); \
        if (code == 0 && (nb != 5 || !(b[0] >= 0 && b[0] <= 16) || b[0] != (double)(uint32_t)b[0])) { code = RM_BEAMS_INVALID_INPUT; } \
        if (code == 0) { const rm_beams_beam value = {(uint32_t)b[0], {b[1], b[2], b[3], b[4]}}; \
            code = rm_beams_##name(&value, &out, NULL); } return array_result(code, &out, 4); }
static int near_input(const rm_measured *inputs, size_t j) {
    const double v = inputs[j].value; const double u = inputs[j].std_dev;
    if (j == 0 || j >= 3) { return u > 0 && v <= 2 * u; }
    const double distance_u = hypot(inputs[0].std_dev, u);
    return (u > 0 && v <= 2 * u) || (distance_u > 0 && inputs[0].value - v <= 2 * distance_u);
}
static size_t append_warning(char *text, size_t capacity, size_t used, const char *input) {
    if (used >= capacity) { return used; }
    const int written = snprintf(text + used, capacity - used, "%s%s", used == 0 ? "near_limit: " : ", ", input);
    return written > 0 ? used + (size_t)written : used;
}
static void uncertain_note(char *text, size_t capacity, int32_t note, const char *const *names,
                           const rm_measured *inputs, size_t n) {
    size_t used = 0;
    for (size_t j = 0; j < n; ++j) {
        if (near_input(inputs, j)) { used = append_warning(text, capacity, used, names[j]); }
    }
    if (note == 0) { return; }
    const size_t index = (size_t)((uint32_t)note >> 8);
    const char *input = index > 0 && index <= n ? names[index - 1] : "input";
    if (n >= 3) {
        const double seam_u = hypot(inputs[1].std_dev, inputs[2].std_dev);
        if (seam_u > 0 && fabs(inputs[2].value - inputs[1].value) <= 2 * seam_u) { input = "load_x - section"; }
    }
    (void)append_warning(text, capacity, used, input);
}
/* Keep text and cells in thread-local storage until the next call on this thread. */
static XLOPER12 *uncertain_result(int32_t code, rm_measured_out out, const rm_beams_error_detail *detail,
                                const char *const *names, const rm_measured *inputs, size_t n) {
    static _Thread_local XLOPER12 cells[3];
    static _Thread_local XCHAR text[256];
    char note[256] = "";
    cells[0].xltype = xltypeNum; cells[1].xltype = xltypeNum;
    cells[0].val.num = out.value; cells[1].val.num = out.std_dev;
    if (code != 0) {
        cells[0].xltype = xltypeErr; cells[1].xltype = xltypeErr;
        cells[0].val.err = xlerrNum; cells[1].val.err = xlerrNum;
        (void)snprintf(note, sizeof note, "%s: %s", detail->field, detail->reason);
    } else { uncertain_note(note, sizeof note, out.note, names, inputs, n); }
    string_value(&cells[2], text, note);
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = 1; result.val.array.columns = 3;
    return &result;
}
/* A Q operand preserves an empty deviation cell, unlike Excel's numeric coercion. */
static int deviation(XLOPER12 *cell, double *value) {
    XLOPER12 target = {.val.integer = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 coerced = {0}; XLOPER12 *args[] = {cell, &target};
    const int status = Excel12v(xlCoerce, &coerced, 2, args);
    const XLOPER12 *number = &coerced;
    const uint32_t type = coerced.xltype & ~(uint32_t)xlbitXLFree;
    if (type == xltypeMulti && coerced.val.array.rows == 1 && coerced.val.array.columns == 1 &&
        coerced.val.array.lparray != NULL) { number = coerced.val.array.lparray; }
    int ok = status == xlretSuccess;
    if (number->xltype == xltypeNil || number->xltype == xltypeMissing) { *value = 0; }
    else if (number->xltype == xltypeNum) { *value = number->val.num; }
    else if (number->xltype == xltypeInt) { *value = (double)number->val.integer; }
    else { ok = 0; }
    if ((coerced.xltype & xlbitXLFree) != 0) { XLOPER12 *release[] = {&coerced}; (void)Excel12v(xlFree, NULL, 1, release); }
    return ok && (*value <= DBL_MAX) && *value >= 0;
}
#define U_TWO(name) \
    __declspec(dllexport) XLOPER12 *xll_##name(double span, double load_x, XLOPER12 *std_span, XLOPER12 *std_load_x); \
    XLOPER12 *xll_##name(double span, double load_x, XLOPER12 *std_span, XLOPER12 *std_load_x) { \
    rm_measured_out out = {0}; rm_beams_error_detail detail = {0}; \
    int32_t code = 0; \
    double u_span = 0; \
    double u_load_x = 0; \
    if (code == 0 && !deviation(std_span, &u_span)) { code = RM_BEAMS_INVALID_INPUT; (void)snprintf(detail.field, sizeof detail.field, "std_dev"); (void)snprintf(detail.reason, sizeof detail.reason, "must be finite and nonnegative"); } \
    if (code == 0 && !deviation(std_load_x, &u_load_x)) { code = RM_BEAMS_INVALID_INPUT; (void)snprintf(detail.field, sizeof detail.field, "std_dev"); (void)snprintf(detail.reason, sizeof detail.reason, "must be finite and nonnegative"); } \
    if (code == 0) { code = rm_beams_##name((rm_measured){span, u_span}, (rm_measured){load_x, u_load_x}, &out, &detail); } \
    static const char *const names[] = {"span", "load_x"}; \
    const rm_measured inputs[] = {{span, u_span}, {load_x, u_load_x}}; \
    return uncertain_result(code, out, &detail, names, inputs, 2); }
#define U_THREE(name) \
    __declspec(dllexport) XLOPER12 *xll_##name(double span, double section, double load_x, XLOPER12 *std_span, XLOPER12 *std_section, XLOPER12 *std_load_x); \
    XLOPER12 *xll_##name(double span, double section, double load_x, XLOPER12 *std_span, XLOPER12 *std_section, XLOPER12 *std_load_x) { \
    rm_measured_out out = {0}; rm_beams_error_detail detail = {0}; \
    int32_t code = 0; \
    double u_span = 0; \
    double u_section = 0; \
    double u_load_x = 0; \
    if (code == 0 && !deviation(std_span, &u_span)) { code = RM_BEAMS_INVALID_INPUT; (void)snprintf(detail.field, sizeof detail.field, "std_dev"); (void)snprintf(detail.reason, sizeof detail.reason, "must be finite and nonnegative"); } \
    if (code == 0 && !deviation(std_section, &u_section)) { code = RM_BEAMS_INVALID_INPUT; (void)snprintf(detail.field, sizeof detail.field, "std_dev"); (void)snprintf(detail.reason, sizeof detail.reason, "must be finite and nonnegative"); } \
    if (code == 0 && !deviation(std_load_x, &u_load_x)) { code = RM_BEAMS_INVALID_INPUT; (void)snprintf(detail.field, sizeof detail.field, "std_dev"); (void)snprintf(detail.reason, sizeof detail.reason, "must be finite and nonnegative"); } \
    if (code == 0) { code = rm_beams_##name((rm_measured){span, u_span}, (rm_measured){section, u_section}, (rm_measured){load_x, u_load_x}, &out, &detail); } \
    static const char *const names[] = {"span", "section", "load_x"}; \
    const rm_measured inputs[] = {{span, u_span}, {section, u_section}, {load_x, u_load_x}}; \
    return uncertain_result(code, out, &detail, names, inputs, 3); }
#define U_FIVE(name) \
    __declspec(dllexport) XLOPER12 *xll_##name(double span, double section, double load_x, double e, double i, XLOPER12 *std_span, XLOPER12 *std_section, XLOPER12 *std_load_x, XLOPER12 *std_e, XLOPER12 *std_i); \
    XLOPER12 *xll_##name(double span, double section, double load_x, double e, double i, XLOPER12 *std_span, XLOPER12 *std_section, XLOPER12 *std_load_x, XLOPER12 *std_e, XLOPER12 *std_i) { \
    rm_measured_out out = {0}; rm_beams_error_detail detail = {0}; \
    int32_t code = 0; \
    double u_span = 0; \
    double u_section = 0; \
    double u_load_x = 0; \
    double u_e = 0; \
    double u_i = 0; \
    if (code == 0 && !deviation(std_span, &u_span)) { code = RM_BEAMS_INVALID_INPUT; (void)snprintf(detail.field, sizeof detail.field, "std_dev"); (void)snprintf(detail.reason, sizeof detail.reason, "must be finite and nonnegative"); } \
    if (code == 0 && !deviation(std_section, &u_section)) { code = RM_BEAMS_INVALID_INPUT; (void)snprintf(detail.field, sizeof detail.field, "std_dev"); (void)snprintf(detail.reason, sizeof detail.reason, "must be finite and nonnegative"); } \
    if (code == 0 && !deviation(std_load_x, &u_load_x)) { code = RM_BEAMS_INVALID_INPUT; (void)snprintf(detail.field, sizeof detail.field, "std_dev"); (void)snprintf(detail.reason, sizeof detail.reason, "must be finite and nonnegative"); } \
    if (code == 0 && !deviation(std_e, &u_e)) { code = RM_BEAMS_INVALID_INPUT; (void)snprintf(detail.field, sizeof detail.field, "std_dev"); (void)snprintf(detail.reason, sizeof detail.reason, "must be finite and nonnegative"); } \
    if (code == 0 && !deviation(std_i, &u_i)) { code = RM_BEAMS_INVALID_INPUT; (void)snprintf(detail.field, sizeof detail.field, "std_dev"); (void)snprintf(detail.reason, sizeof detail.reason, "must be finite and nonnegative"); } \
    if (code == 0) { code = rm_beams_##name((rm_measured){span, u_span}, (rm_measured){section, u_section}, (rm_measured){load_x, u_load_x}, (rm_measured){e, u_e}, (rm_measured){i, u_i}, &out, &detail); } \
    static const char *const names[] = {"span", "section", "load_x", "e", "i"}; \
    const rm_measured inputs[] = {{span, u_span}, {section, u_section}, {load_x, u_load_x}, {e, u_e}, {i, u_i}}; \
    return uncertain_result(code, out, &detail, names, inputs, 5); }
static void string_value(XLOPER12 *out, XCHAR *buffer, const char *text);
#define KIND_TEXT(name) \
    __declspec(dllexport) XLOPER12 *xll_##name(double kind); \
    XLOPER12 *xll_##name(double kind) { \
        static _Thread_local XCHAR buffer[256]; \
        if (!(kind >= 0 && kind <= 16) || kind != (double)(uint32_t)kind) { return finish(RM_BEAMS_INVALID_INPUT, 0); } \
        string_value(&result, buffer, rm_beams_kind_name((uint32_t)kind)); return &result; }
#define VERSION_TEXT(name) \
    __declspec(dllexport) XLOPER12 *xll_##name(void); \
    XLOPER12 *xll_##name(void) { \
        static _Thread_local XCHAR buffer[256]; \
        string_value(&result, buffer, rm_beams_version()); return &result; }
#define CHECK(name) \
    __declspec(dllexport) XLOPER12 *xll_##name(double length, double case_kind, double a, double load, double e, double i, double extreme_fibre); \
    XLOPER12 *xll_##name(double length, double case_kind, double a, double load, double e, double i, double extreme_fibre) { \
        rm_beams_beam_check_t out = {0}; \
        if (!(case_kind >= 0 && case_kind <= 7) || case_kind != (double)(int32_t)case_kind) { return finish(RM_BEAMS_INVALID_INPUT, 0); } \
        const int32_t code = rm_beams_beam_check(length, (int32_t)case_kind, a, load, e, i, extreme_fibre, &out, NULL); \
        const double values[] = {out.force_a, out.force_b, out.moment_a, out.moment_b, out.largest_shear, \
            out.moment_value, out.moment_x, out.deflection_value, out.deflection_x, out.stress, \
            out.has_span_ratio ? out.span_ratio : 0, (double)out.has_span_ratio}; \
        XLOPER12 *value = array_result(code, values, 12); \
        if (code == 0 && !out.has_span_ratio) { \
            static _Thread_local XCHAR empty[] = {0}; \
            value->val.array.lparray[10].xltype = xltypeStr; value->val.array.lparray[10].val.str = empty; } \
        return value; }
#define TYPE_KIND_TEXT "QB$"
#define ARGS_KIND_TEXT "kind"
#define TYPE_VERSION_TEXT "Q$"
#define ARGS_VERSION_TEXT ""
#define TYPE_CHECK "QBBBBBBB$"
#define ARGS_CHECK "length,case_kind,a,load,e,i,extreme_fibre"
#define UDF(name, id, shape, help) shape(name)
#include "udf_list.h"
#undef UDF
#define TYPE_U_TWO "QBBQQ$"
#define ARGS_U_TWO "span,load_x,std_span,std_load_x"
#define TYPE_U_THREE "QBBBQQQ$"
#define ARGS_U_THREE "span,section,load_x,std_span,std_section,std_load_x"
#define TYPE_U_FIVE "QBBBBBQQQQQ$"
#define ARGS_U_FIVE "span,section,load_x,e,i,std_span,std_section,std_load_x,std_e,std_i"
#define TYPE_TWO "QBB$"
#define TYPE_THREE "QBBB$"
#define TYPE_FIVE "QBBBBB$"
#define TYPE_MOVING_AT "QBBQQ$"
#define TYPE_MOVING "QBQQ$"
#define TYPE_SEARCH "QQBBQ$"
#define TYPE_ENDS "QQ$"
#define TYPE_CONT_AT "QQBBBB$"
#define TYPE_CONT_EXT "QQBB$"
#define TYPE_STIFF "QQQ$"
#define TYPE_LOADED_REACT "QBBQ$"
#define TYPE_LOADED_AT "QBBQBBB$"
#define TYPE_LOADED_EXT "QBBQBB$"
#define TYPE_BEAM_REACT "QQ$"
#define ARGS_LOADED_REACT "length,supports,loads"
#define ARGS_LOADED_AT "length,supports,loads,x,e,i"
#define ARGS_LOADED_EXT "length,supports,loads,e,i"
#define ARGS_BEAM_REACT "beam"
#define TYPE_STIFF_AT "QQQBB$"
#define ARGS_STIFF "spans,supports"
#define ARGS_STIFF_AT "spans,supports,span,x"
#define ARGS_FIVE "span,section,load_x,e,i"
#define ARGS_MOVING_AT "span,section,axles,spacings"
#define ARGS_MOVING "span,axles,spacings"
#define ARGS_SEARCH "beam,e,i,couples"
#define ARGS_ENDS "spans"
#define ARGS_CONT_AT "spans,span,x,e,i"
#define ARGS_CONT_EXT "spans,e,i"
#define ARGS_TWO "span,load_x"
#define ARGS_THREE "span,section,load_x"
#define UDF(name, id, shape, help) {"xll_" #name, TYPE_##shape, "BEAMS." #id, ARGS_##shape, help},
static const struct { const char *proc, *type, *name, *args, *help; } rows[] = {
#include "udf_list.h"
};
#undef UDF
/* Each registration operand owns its Pascal UTF-16 buffer until Excel returns. */
static void string_value(XLOPER12 *out, XCHAR *buffer, const char *text) {
    size_t n = strlen(text);
    if (n > 255) { n = 255; }
    for (size_t i = 0; i < n; ++i) { buffer[i + 1] = (unsigned char)text[i]; }
    buffer[0] = (XCHAR)n; out->xltype = xltypeStr; out->val.str = buffer;
}
static int register_row(size_t row, XLOPER12 *module) {
    if (row >= sizeof rows / sizeof rows[0]) { return 0; }
    const size_t nargs = strlen(rows[row].type) - 2;
    const char *texts[] = {rows[row].proc, rows[row].type, rows[row].name, rows[row].args,
        "", "ricemath beams", "", "", rows[row].help};
    XLOPER12 values[19] = {0}; XLOPER12 *args[20] = {module};
    XLOPER12 registered = {0}; XCHAR buffers[19][256];
    for (size_t j = 0; j < 9 + nargs; ++j) {
        string_value(&values[j], buffers[j], j < 9 ? texts[j] : rows[row].help);
        if (j == 4) { values[j].xltype = xltypeNum; values[j].val.num = 1; }
        args[j + 1] = &values[j];
    }
    const int status = Excel12v(xlfRegister, &registered, (int)(10 + nargs), args);
    const int ok = status == xlretSuccess && (registered.xltype & ~(uint32_t)xlbitXLFree) == xltypeNum;
    if ((registered.xltype & xlbitXLFree) != 0) { XLOPER12 *release[] = {&registered}; (void)Excel12v(xlFree, NULL, 1, release); }
    return ok;
}
__declspec(dllexport) int xlAutoOpen(void);
int xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    _Static_assert(sizeof address == sizeof callback, "Windows function pointer size");
    memcpy((void *)&callback, (const void *)&address, sizeof callback);
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0};
    if (Excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) { if (!register_row(i, &module)) { ok = 0; break; } }
    XLOPER12 *release[] = {&module}; (void)Excel12v(xlFree, NULL, 1, release);
    return ok;
}
__declspec(dllexport) int xlAutoClose(void);
int xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *xlAddInManagerInfo12(const XLOPER12 *action);
XLOPER12 *xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR name[256];
    if (action != NULL && action->xltype == xltypeNum && action->val.num == 1) { string_value(&result, name, "ricemath beams"); return &result; }
    result.xltype = xltypeErr; result.val.err = xlerrValue; return &result;
}
