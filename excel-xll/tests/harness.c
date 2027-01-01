#include <stddef.h>
#include <corecrt.h> // IWYU pragma: keep
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include "xll_abi.h"
#include "ricemath_beams.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include <winnls.h>
#include <stringapiset.h>
#include <errhandlingapi.h>
#include <wchar.h>
#include "docs.h"

/* Pin interface facts independently of the declarations used by the XLL. */
_Static_assert(xlfRegister == 149 && xlFree == 0x4000 && xlGetName == 0x4009 && xlCoerce == 0x4002,
               "Excel callback function numbers");
_Static_assert(xlerrNum == 36 && xlerrValue == 15, "Excel cell error codes");
_Static_assert(offsetof(XLOPER12, val.array.rows) == 8 && offsetof(XLOPER12, val.array.columns) == 12,
               "Windows x64 multi-value dimensions");
#define TYPE_U_TWO "QBBQQ$"
#define TYPE_U_THREE "QBBBQQQ$"
#define TYPE_U_FIVE "QBBBBBQQQQQ$"
#define TYPE_KIND_TEXT "QB$"
#define TYPE_VERSION_TEXT "Q$"
#define TYPE_CHECK "QBBBBBBB$"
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
#define TYPE_STIFF_AT "QQQBB$"
#define TYPE_LOADED_REACT "QBBQ$"
#define TYPE_LOADED_AT "QBBQBBB$"
#define TYPE_LOADED_EXT "QBBQBB$"
#define TYPE_BEAM_REACT "QQ$"
#define UDF(name, id, shape, help) {"xll_" #name, "BEAMS." #id, TYPE_##shape, help},
static const struct { const char *proc, *name, *type, *help; } rows[] = {
#include "udf_list.h"
};
#undef UDF
static unsigned seen[sizeof rows / sizeof rows[0]];
static unsigned failures, freed;
static int reject_registration, reject_name, reject_callback;
static XCHAR module_name[] = {11, 'h','a','r','n','e','s','s','.','x','l','l'};
static void check_at(int ok, int line) { if (!ok) { ++failures; (void)fprintf(stderr, "check failed at line %d\n", line); } }
#define check(ok) check_at((ok), __LINE__)
static int equal(const XLOPER12 *value, const char *text) {
    size_t n = strlen(text);
    if (value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (value->val.str[i + 1] != (unsigned char)text[i]) { return 0; } }
    return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *out);
int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *out) {
    if (function == xlGetName) {
        check(count == 0); if (reject_name) { return 1; } out->xltype = xltypeStr; out->val.str = module_name; return xlretSuccess;
    }
    if (function == xlFree) { check(count == 1); ++freed; return xlretSuccess; }
    if (function == xlCoerce && count == 2) { *out = *args[0]; return xlretSuccess; }
    if (function != xlfRegister || count < 10) { check(0); return 1; }
    size_t row = 0;
    while (row < sizeof rows / sizeof rows[0]) {
        if (equal(args[1], rows[row].proc)) { break; }
        ++row;
    }
    if (row == sizeof rows / sizeof rows[0]) { check(0); return 1; }
    ++seen[row];
    check(count == (int)(8 + strlen(rows[row].type)));
    check(equal(args[0], "harness.xll"));
    check(equal(args[2], rows[row].type) && equal(args[3], rows[row].name));
    check(equal(args[6], "ricemath beams") && args[5]->xltype == xltypeNum && args[5]->val.num == 1);
    check(equal(args[9], rows[row].help));
    check(args[4]->xltype == xltypeStr && (args[4]->val.str[0] > 0 || strcmp(rows[row].name, "BEAMS.VERSION") == 0));
    if (reject_callback) { return 1; }
    out->xltype = reject_registration ? xltypeErr : xltypeNum;
    out->val.err = xlerrValue;
    return xlretSuccess;
}
static FARPROC symbol(HMODULE dll, const char *name) {
    FARPROC address = GetProcAddress(dll, name); check(address != NULL); return address;
}
static void check_result(int32_t code, const XLOPER12 *got, double expected) {
    if (got == NULL) { check(0); return; }
    uint64_t actual_bits = 0;
    uint64_t expected_bits = 0;
    memcpy(&actual_bits, &got->val.num, sizeof actual_bits);
    memcpy((void *)&expected_bits, (const void *)&expected, sizeof expected_bits);
    if (rm_beams_error_kind(code) == RM_BEAMS_OK) { check(got->xltype == xltypeNum && actual_bits == expected_bits); }
    else { check(got->xltype == xltypeErr && got->val.err == xlerrNum); }
}
#define TEST_TWO(name) static void test_##name(HMODULE dll) { \
    XLOPER12 *(*fn)(double, double); FARPROC udf_address = symbol(dll, "xll_" #name); \
    memcpy((void *)&fn, (const void *)&udf_address, sizeof fn); \
    if (fn != NULL) { \
        const double inputs[][2] = {{10, 3}, {10, 0}, {10, 10}, {0, 1}, {10, -1}, {10, 11}, {NAN, 1}, {10, INFINITY}}; \
        for (size_t j = 0; j < sizeof inputs / sizeof inputs[0]; ++j) { \
            double expected = 0; int32_t code = rm_beams_##name(inputs[j][0], inputs[j][1], &expected, NULL); \
            const XLOPER12 *got = fn(inputs[j][0], inputs[j][1]); \
            check_result(code, got, expected); \
        } \
    } \
}
#define TEST_THREE(name) static void test_##name(HMODULE dll) { \
    XLOPER12 *(*fn)(double, double, double); FARPROC udf_address = symbol(dll, "xll_" #name); \
    memcpy((void *)&fn, (const void *)&udf_address, sizeof fn); \
    if (fn != NULL) { \
        const double inputs[][3] = {{10, 4, 3}, {10, 4, 4}, {10, 0, 0}, {10, 10, 10}, {0, 1, 1}, {10, -1, 3}, {10, 4, 11}, {10, NAN, 1}}; \
        for (size_t j = 0; j < sizeof inputs / sizeof inputs[0]; ++j) { \
            double expected = 0; int32_t code = rm_beams_##name(inputs[j][0], inputs[j][1], inputs[j][2], &expected, NULL); \
            const XLOPER12 *got = fn(inputs[j][0], inputs[j][1], inputs[j][2]); \
            check_result(code, got, expected); \
        } \
    } \
}
#define TEST_U_TWO(name)
#define TEST_U_THREE(name)
#define TEST_U_FIVE(name)
#define TEST_FIVE(name)
#define TEST_MOVING_AT(name)
#define TEST_MOVING(name)
#define TEST_SEARCH(name)
#define TEST_ENDS(name)
#define TEST_CONT_AT(name)
#define TEST_CONT_EXT(name)
#define TEST_STIFF(name)
#define TEST_STIFF_AT(name)
#define TEST_LOADED_REACT(name)
#define TEST_LOADED_AT(name)
#define TEST_LOADED_EXT(name)
#define TEST_KIND_TEXT(name)
#define TEST_VERSION_TEXT(name)
#define TEST_CHECK(name)
#define TEST_BEAM_REACT(name)
#define UDF(name, id, shape, help) TEST_##shape(name)
#include "udf_list.h"
#undef UDF
/* Replay helpers (inlined so the harness builds as one translation unit). */
enum Shape { TWO, THREE, FIVE, MOVING_AT, MOVING, SEARCH, ENDS, CONT_AT, CONT_EXT, U_TWO, U_THREE, U_FIVE, STIFF, STIFF_AT, LOADED_REACT, LOADED_AT, LOADED_EXT, BEAM_REACT, KIND_TEXT, VERSION_TEXT, CHECK };
#define UDF(name, id, shape, help) {#name, shape},
static const struct { const char *name; enum Shape shape; } replay_rows[] = {
#include "udf_list.h"
};
#undef UDF
static XLOPER12 multi(XLOPER12 *cells, const double *values, size_t n) {
    for (size_t j = 0; j < n; ++j) { cells[j].xltype = xltypeNum; cells[j].val.num = values[j]; }
    XLOPER12 value = {.val.array = {cells, 1, (int32_t)n}, .xltype = xltypeMulti}; return value;
}
#define PARAMETERS(...) __VA_ARGS__
#define CALL(signature, arguments) { XLOPER12 *(*fn)(PARAMETERS signature); \
    memcpy((void *)&fn, (const void *)&address, sizeof fn); return fn arguments; }
static XLOPER12 *invoke_train(FARPROC address, enum Shape shape, const double *a, size_t n) {
    static XLOPER12 cells[2][256]; static XLOPER12 v[2];
    const size_t k = shape == MOVING ? 1u : 2u;
    if (n < k + 2 || !(a[k] >= 0 && a[k] <= 256 && a[k + 1] >= 0 && a[k + 1] <= 256)) { return NULL; }
    const size_t na = (size_t)a[k]; const size_t ns = (size_t)a[k + 1];
    if (a[k] != (double)na || a[k + 1] != (double)ns || n != k + 2 + na + ns) { return NULL; }
    v[0] = multi(cells[0], a + k + 2, na); v[1] = multi(cells[1], a + k + 2 + na, ns);
    if (shape == MOVING) { CALL((double, XLOPER12 *, XLOPER12 *), (a[0], &v[0], &v[1])); }
    CALL((double, double, XLOPER12 *, XLOPER12 *), (a[0], a[1], &v[0], &v[1]));
}
static XLOPER12 *invoke_continuous(FARPROC address, enum Shape shape, const double *a, size_t n) {
    static XLOPER12 cells[64];
    static XLOPER12 spans;
    if (n == 0 || !(a[0] >= 0 && a[0] <= 16)) { return NULL; }
    const size_t count = (size_t)a[0]; const size_t k = 1 + 4 * count;
    static const size_t tails[] = {0, 4, 2};
    const size_t tail = tails[shape - ENDS];
    if (a[0] != (double)count || n != k + tail) { return NULL; }
    spans = multi(cells, a + 1, 4 * count);
    if (shape == ENDS) { CALL((XLOPER12 *), (&spans)); }
    if (shape == CONT_EXT) { CALL((XLOPER12 *, double, double), (&spans, a[k], a[k + 1])); }
    CALL((XLOPER12 *, double, double, double, double), (&spans, a[k], a[k + 1], a[k + 2], a[k + 3]));
}
/* Loaded beam layout: length, supports, load count, five cells for each load, then the tail (x, e, i; e, i; nothing). */
static XLOPER12 *invoke_loaded(FARPROC address, enum Shape shape, const double *a, size_t n) {
    static XLOPER12 cells[256]; static XLOPER12 loads;
    if (n < 3 || !(a[2] >= 0 && a[2] <= 50) || a[2] != (double)(size_t)a[2]) { return NULL; }
    const size_t count = 5 * (size_t)a[2];
    size_t tail = 0;
    if (shape == LOADED_AT) { tail = 3; }
    if (shape == LOADED_EXT) { tail = 2; }
    if (n != 3 + count + tail) { return NULL; }
    loads = multi(cells, a + 3, count);
    if (shape == LOADED_REACT) { CALL((double, double, XLOPER12 *), (a[0], a[1], &loads)); }
    if (shape == LOADED_EXT) { CALL((double, double, XLOPER12 *, double, double), (a[0], a[1], &loads, a[3 + count], a[4 + count])); }
    CALL((double, double, XLOPER12 *, double, double, double), (a[0], a[1], &loads, a[3 + count], a[4 + count], a[5 + count]));
}
static XLOPER12 *invoke(HMODULE dll, const char *name, enum Shape shape, const double *a, size_t n) {
    char proc[96]; (void)snprintf(proc, sizeof proc, "xll_%s", name);
    FARPROC address = symbol(dll, proc); if (address == NULL) { return NULL; }
    static const size_t scalar_counts[] = {2, 3, 5};
    if (n > 256) { return NULL; }
    if (shape <= FIVE && n != scalar_counts[shape]) { return NULL; }
    if (shape == TWO) { CALL((double, double), (a[0], a[1])); }
    if (shape == THREE) { CALL((double, double, double), (a[0], a[1], a[2])); }
    if (shape == FIVE) { CALL((double, double, double, double, double), (a[0], a[1], a[2], a[3], a[4])); }
    if (shape >= LOADED_REACT && shape <= LOADED_EXT) { return invoke_loaded(address, shape, a, n); }
    if (shape == BEAM_REACT) {
        static XLOPER12 cells[5]; static XLOPER12 beam;
        if (n != 5) { return NULL; }
        beam = multi(cells, a, 5);
        CALL((XLOPER12 *), (&beam));
    }
    if (shape == MOVING || shape == MOVING_AT) { return invoke_train(address, shape, a, n); }
    if (shape == SEARCH) {
        static XLOPER12 cells[2][256]; static XLOPER12 v[2];
        if (n < 8 || a[7] != (double)(n - 8)) { return NULL; }
        v[0] = multi(cells[0], a, 5); v[1] = multi(cells[1], a + 8, n - 8);
        CALL((XLOPER12 *, double, double, XLOPER12 *), (&v[0], a[5], a[6], &v[1]));
    }
    return invoke_continuous(address, shape, a, n);
}
#undef CALL
static unsigned hex_digit(unsigned char c) {
    if (c >= '0' && c <= '9') { return (unsigned)(c - '0'); }
    if (c >= 'a' && c <= 'f') { return (unsigned)(c - 'a') + 10; }
    if (c >= 'A' && c <= 'F') { return (unsigned)(c - 'A') + 10; }
    return 16;
}
/* A dash means no values; every other field is a complete list of f64 bits. */
static size_t unhex(const char *text, double *values) {
    if (strcmp(text, "-") == 0) { return 0; }
    size_t n = 0;
    for (;;) {
        uint64_t bits = 0;
        for (size_t j = 0; j < 16; ++j) {
            const unsigned digit = hex_digit((unsigned char)*text);
            if (digit == 16) { return 257; }
            bits = (bits << 4) | digit; ++text;
        }
        if (n == 256) { return 257; }
        memcpy(&values[n++], &bits, sizeof bits);
        if (*text == '\0') { return n; }
        if (*text++ != ',') { return 257; }
    }
}
static int same_bits(double a, double b) {
    uint64_t x = 0; uint64_t y = 0;
    memcpy((void *)&x, (const void *)&a, sizeof x); memcpy((void *)&y, (const void *)&b, sizeof y); return x == y;
}
static int replay_equal(const XLOPER12 *got, int status, const double *expected, size_t n) {
    if (got == NULL) { return 0; }
    if (status != 0) { const int32_t kind = rm_beams_error_kind(status);
        return got->xltype == xltypeErr && got->val.err ==
            (kind == RM_BEAMS_INVALID_INPUT || kind == RM_BEAMS_NO_VALUE ? xlerrNum : xlerrValue); }
    if (got->xltype == xltypeNum) { return n == 1 && same_bits(got->val.num, expected[0]); }
    if (got->xltype != xltypeMulti || got->val.array.rows != 1 || got->val.array.columns != (int32_t)n) { return 0; }
    for (size_t j = 0; j < n; ++j) { const XLOPER12 *cell = &got->val.array.lparray[j];
        if (cell->xltype != xltypeNum || !same_bits(cell->val.num, expected[j])) { return 0; } }
    return 1;
}
static int split_fields(char *line, char **fields) {
    fields[0] = line;
    for (size_t j = 1; j < 9; ++j) {
        fields[j] = strchr(fields[j - 1], '\t'); if (fields[j] == NULL) { return 0; } *fields[j]++ = '\0';
    }
    return strcmp(fields[0], "R") == 0;
}
static void replay(HMODULE dll, const char *path) {
    FILE *input = fopen(path, "r"); if (input == NULL) { (void)fprintf(stderr, "Missing results file: %s\n", path); check(0); return; }
    char line[32768]; unsigned total = 0; unsigned replayed = 0; unsigned skipped = 0; unsigned differences = 0; unsigned end = 0;
    while (fgets(line, sizeof line, input) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { end = (unsigned)strtoul(line + 4, NULL, 10); continue; }
        char *fields[9] = {0};
        if (!split_fields(line, fields)) { check(0); continue; }
        ++total; if (strcmp(fields[1], "f64") != 0) { continue; }
        size_t row = 0; while (row < sizeof replay_rows / sizeof replay_rows[0] && strcmp(fields[2], replay_rows[row].name) != 0) { ++row; }
        if (row == sizeof replay_rows / sizeof replay_rows[0]) { ++skipped; continue; }
        double a[256] = {0}; double expected[256] = {0};
        const size_t na = unhex(fields[5], a); const size_t ne = unhex(fields[7], expected); ++replayed;
        const int ok = na <= 256 && ne <= 256 && replay_equal(invoke(dll, fields[2], replay_rows[row].shape, a, na), (int)strtol(fields[6], NULL, 10), expected, ne);
        if (!ok && ++differences <= 10) { (void)fprintf(stderr, "Replay differs: %s %s case %s\n", fields[2], fields[3], fields[4]); }
    }
    check(ferror(input) == 0); check(fclose(input) == 0); check(total == end && total != 0 && replayed != 0); check(differences == 0);
    (void)printf("XLL replay: %u f64 rows, %u unregistered f64 rows, %u total R lines, %u differences\n", replayed, skipped, total, differences);
}
/* Given malformed replay fields, reject them before dispatching a UDF. */
static void test_replay_fields(void) {
    double values[256] = {0};
    check(unhex("-", values) == 0);
    check(unhex("8000000000000000", values) == 1 && same_bits(values[0], -0.0));
    const char *bad[] = {"", "0", "-1", "0000000000000000,", "10000000000000000", "000000000000000g"};
    for (size_t j = 0; j < sizeof bad / sizeof bad[0]; ++j) { check(unhex(bad[j], values) > 256); }
    XLOPER12 error = {.val.err = xlerrNum, .xltype = xltypeErr};
    check(replay_equal(&error, RM_BEAMS_INVALID_INPUT + 256, values, 0));
    error.val.err = xlerrValue;
    check(replay_equal(&error, RM_BEAMS_LENGTH_MISMATCH + 256, values, 0));
}
/* Given incomplete replay arguments, no registered UDF is called. */
static void test_replay_shapes(HMODULE dll) {
    for (size_t j = 0; j < sizeof replay_rows / sizeof replay_rows[0]; ++j) {
        check(invoke(dll, replay_rows[j].name, replay_rows[j].shape, NULL, 0) == NULL);
    }
}
static void test_extra(HMODULE dll) {
    double influence[] = {10, 4, 3, 200, 4}; double scalar = 0;
    int32_t code = rm_beams_influence_deflection(10, 4, 3, 200, 4, &scalar, NULL);
    check_result(code, invoke(dll, "influence_deflection", FIVE, influence, 5), scalar);
    code = rm_beams_influence_slope(10, 4, 3, 200, 4, &scalar, NULL);
    check_result(code, invoke(dll, "influence_slope", FIVE, influence, 5), scalar);
    const double train[] = {10, 4, 2, 1, 8, 12, 2}; const double axles[] = {8, 12}; const double spacings[] = {2};
    rm_beams_moving_moment moving = {0}; double expected[64] = {0};
    code = rm_beams_moving_max_moment_at(10, 4, axles, 2, spacings, 1, &moving, NULL);
    memcpy(expected, &moving, sizeof moving); check(replay_equal(invoke(dll, "moving_max_moment_at", MOVING_AT, train, 7), code, expected, 3));
    const double train_all[] = {10, 2, 1, 8, 12, 2};
    code = rm_beams_moving_max_moment(10, axles, 2, spacings, 1, &moving, NULL);
    memcpy(expected, &moving, sizeof moving); check(replay_equal(invoke(dll, "moving_max_moment", MOVING, train_all, 6), code, expected, 3));
    double search[] = {0, 10, 3, 2, 0, 200, 4, 0}; rm_beams_beam beam = {0, {10, 3, 2, 0}}; rm_beams_extremes_t extremes = {0};
    code = rm_beams_search_extremes(&beam, 200, 4, NULL, 0, &extremes, NULL);
    memcpy(expected, &extremes, sizeof extremes); check(replay_equal(invoke(dll, "search_extremes", SEARCH, search, 8), code, expected, 4));
    const rm_beams_span_load spans[] = {{5, 2, 1, 2}, {4, 1, 0, 0}};
    double continuous[] = {2, 5, 2, 1, 2, 4, 1, 0, 0, 1, 2, 200, 4}; rm_beams_span_ends ends[2] = {0};
    code = rm_beams_continuous_span_ends(spans, 2, ends, NULL);
    memcpy(expected, ends, sizeof ends); check(replay_equal(invoke(dll, "continuous_span_ends", ENDS, continuous, 9), code, expected, 8));
    rm_beams_response response = {0}; code = rm_beams_continuous_at(spans, 2, 1, 2, 200, 4, &response, NULL);
    memcpy(expected, &response, sizeof response); check(replay_equal(invoke(dll, "continuous_at", CONT_AT, continuous, 13), code, expected, 4));
    const double continuous_ext[] = {2, 5, 2, 1, 2, 4, 1, 0, 0, 200, 4}; rm_beams_extremes_t ext[2] = {0};
    code = rm_beams_continuous_extremes(spans, 2, 200, 4, ext, NULL);
    memcpy(expected, ext, sizeof ext); check(replay_equal(invoke(dll, "continuous_extremes", CONT_EXT, continuous_ext, 11), code, expected, 8));
    /* Loaded beams and reactions: the UDF gives the C result bits, and an invalid input gives #NUM!. */
    const double loaded_args[] = {6, 0, 2, 0, 2, 10, 0, 0, 2, 1, 4, 3, 0, 0};
    const rm_beams_load pair[] = {{0, {2, 10, 0, 0}}, {2, {1, 4, 3, 0}}};
    const rm_beams_loaded_beam loaded = {6, 0, pair, 2}; rm_beams_reactions_t lr = {0}; rm_beams_response lat = {0}; rm_beams_extremes_t lex = {0};
    code = rm_beams_loaded_reactions(&loaded, &lr, NULL); memcpy(expected, &lr, sizeof lr);
    check(replay_equal(invoke(dll, "loaded_reactions", LOADED_REACT, loaded_args, 13), code, expected, 4));
    double loaded_at_args[16]; memcpy(loaded_at_args, loaded_args, sizeof loaded_args);
    loaded_at_args[13] = 3; loaded_at_args[14] = 200; loaded_at_args[15] = 4;
    code = rm_beams_loaded_at(&loaded, 3, 200, 4, &lat, NULL); memcpy(expected, &lat, sizeof lat);
    check(replay_equal(invoke(dll, "loaded_at", LOADED_AT, loaded_at_args, 16), code, expected, 4));
    double loaded_ext_args[15]; memcpy(loaded_ext_args, loaded_args, sizeof loaded_args);
    loaded_ext_args[13] = 200; loaded_ext_args[14] = 4;
    code = rm_beams_loaded_extremes(&loaded, 200, 4, &lex, NULL); memcpy(expected, &lex, sizeof lex);
    check(replay_equal(invoke(dll, "loaded_extremes", LOADED_EXT, loaded_ext_args, 15), code, expected, 4));
    double bad_loaded[13]; memcpy(bad_loaded, loaded_args, sizeof bad_loaded); bad_loaded[0] = -1;
    check(replay_equal(invoke(dll, "loaded_reactions", LOADED_REACT, bad_loaded, 13), RM_BEAMS_INVALID_INPUT, expected, 0));
    const double plain_beam[] = {0, 10, 3, 0, 0}; const rm_beams_beam plain = {0, {10, 3, 0, 0}}; rm_beams_reactions_t pr = {0};
    code = rm_beams_reactions(&plain, &pr, NULL); memcpy(expected, &pr, sizeof pr);
    check(replay_equal(invoke(dll, "reactions", BEAM_REACT, plain_beam, 5), code, expected, 4));
    influence[3] = 0; check(replay_equal(invoke(dll, "influence_deflection", FIVE, influence, 5), RM_BEAMS_INVALID_INPUT, expected, 0));
    search[0] = 0.5; check(replay_equal(invoke(dll, "search_extremes", SEARCH, search, 8), RM_BEAMS_INVALID_INPUT, expected, 0));
    continuous[9] = NAN; check(replay_equal(invoke(dll, "continuous_at", CONT_AT, continuous, 13), RM_BEAMS_INVALID_INPUT, expected, 0));
}
static void coverage(void) {
    const char *required[] = {"influence_reaction_a", "influence_reaction_b", "influence_shear", "influence_moment",
        "influence_deflection", "influence_slope", "moving_max_moment_at", "moving_max_moment", "search_extremes",
        "continuous_span_ends", "continuous_at", "continuous_extremes", "stiffness_solve", "stiffness_at",
        "reactions", "loaded_reactions", "loaded_at", "loaded_extremes"};
    for (size_t j = 0; j < sizeof required / sizeof required[0]; ++j) {
        size_t row = 0; while (row < sizeof replay_rows / sizeof replay_rows[0] && strcmp(required[j], replay_rows[row].name) != 0) { ++row; }
        if (row == sizeof replay_rows / sizeof replay_rows[0]) { (void)fprintf(stderr, "Missing UDF row: rm_beams_%s\n", required[j]); check(0); }
    }
}
#include "uncertain.h"
/* Stiffness reference lines of tests/data/stiffness.tsv, read in place: C lines give supports and spans, V lines the values. */
#define STIFF_ROWS 128
#define STIFF_WIDTH 256
static double stiffness_kind(char letter) {
    if (letter == 'P') { return 0; }
    return letter == 'C' ? 1 : 2;
}
static double stiffness_node(char letter) {
    if (letter == 'F') { return 0; }
    return letter == 'P' ? 1 : 2;
}
static size_t stiffness_load(char *text, double *cells) {
    char *save = NULL; const char *kind = strtok_r(text, ",", &save);
    if (kind == NULL) { return 0; }
    cells[0] = stiffness_kind(kind[0]);
    for (size_t j = 1; j < 5; ++j) { const char *value = strtok_r(NULL, ",", &save); cells[j] = value == NULL ? 0 : strtod(value, NULL); }
    return 5;
}
static size_t stiffness_span(char *text, double *cells) {
    char *parts[4] = {text, NULL, NULL, NULL};
    for (size_t j = 1; j < 4; ++j) { parts[j] = strchr(parts[j - 1], ':'); if (parts[j] == NULL) { return 0; } *parts[j]++ = '\0'; }
    size_t n = 4; double loads = 0; char *save = NULL;
    for (char *load = strtok_r(parts[3], "|", &save); load != NULL; load = strtok_r(NULL, "|", &save)) { n += stiffness_load(load, cells + n); ++loads; }
    cells[0] = strtod(parts[0], NULL); cells[1] = strtod(parts[1], NULL); cells[2] = strtod(parts[2], NULL); cells[3] = loads;
    return n;
}
static size_t stiffness_cells(char *text, double *cells) {
    size_t n = 0; char *save = NULL;
    for (char *span = strtok_r(text, ";", &save); span != NULL; span = strtok_r(NULL, ";", &save)) { n += stiffness_span(span, cells + n); }
    return n;
}
/* The scale of each quantity is its largest reference value in the case. */
static int stiffness_row(XLOPER12 *(*fn)(XLOPER12 *, XLOPER12 *, double, double), XLOPER12 *spans, XLOPER12 *supports,
                         const char *line, const double *scale) {
    char copy[STIFF_WIDTH]; char *f[8] = {copy}; (void)snprintf(copy, sizeof copy, "%.255s", line);
    for (size_t j = 1; j < 8; ++j) { f[j] = strchr(f[j - 1], '\t'); if (f[j] == NULL) { return 0; } *f[j]++ = '\0'; }
    const XLOPER12 *got = fn(spans, supports, strtod(f[2], NULL), strtod(f[3], NULL));
    if (got == NULL || got->xltype != xltypeMulti || got->val.array.columns != 4) { return 0; }
    for (size_t k = 0; k < 4; ++k) {
        if (fabs(got->val.array.lparray[k].val.num - strtod(f[4 + k], NULL)) > 1e-12 * scale[k]) { return 0; }
    }
    return 1;
}
static void stiffness_scale(const char *line, double *scale) {
    const char *at = line;
    for (size_t j = 0; j < 4 && at != NULL; ++j) { at = strchr(at, '\t'); if (at != NULL) { ++at; } }
    for (size_t k = 0; k < 4 && at != NULL; ++k) { scale[k] = fmax(scale[k], fabs(strtod(at, NULL))); at = strchr(at, '\t'); if (at != NULL) { ++at; } }
}
static void stiffness_case(HMODULE dll, const char *name, const char *supports_text, char *spans_text, char (*lines)[STIFF_WIDTH], size_t row_count) {
    static XLOPER12 cells_a[256]; static XLOPER12 cells_b[17];
    double data[256] = {0}; double codes[17] = {0}; size_t nodes = 0; const size_t length = strlen(supports_text);
    const size_t n = stiffness_cells(spans_text, data);
    for (; nodes < length && nodes < 17; ++nodes) { codes[nodes] = stiffness_node(supports_text[nodes]); }
    XLOPER12 spans = multi(cells_a, data, n); XLOPER12 supports = multi(cells_b, codes, nodes);
    FARPROC address = symbol(dll, "xll_stiffness_at"); XLOPER12 *(*fn)(XLOPER12 *, XLOPER12 *, double, double);
    memcpy((void *)&fn, (const void *)&address, sizeof fn); if (fn == NULL || n == 0) { check(0); return; }
    double scale[4] = {0}; char key[STIFF_WIDTH]; (void)snprintf(key, sizeof key, "V\t%s\t", name);
    for (size_t r = 0; r < row_count; ++r) { if (strncmp(lines[r], key, strlen(key)) == 0) { stiffness_scale(lines[r], scale); } }
    for (size_t r = 0; r < row_count; ++r) {
        if (strncmp(lines[r], key, strlen(key)) != 0) { continue; }
        const int ok = stiffness_row(fn, &spans, &supports, lines[r], scale);
        if (!ok) { (void)fprintf(stderr, "Stiffness differs: %s\n", lines[r]); }
        check(ok);
    }
}
static size_t stiffness_read(char (*lines)[STIFF_WIDTH]) {
    FILE *input = fopen("tests/data/stiffness.tsv", "rb"); size_t count = 0;
    if (input == NULL) { check(0); return 0; }
    while (count < STIFF_ROWS && fgets(lines[count], STIFF_WIDTH, input) != NULL) { if (lines[count][0] == 'V' || lines[count][0] == 'C') { ++count; } }
    check(ferror(input) == 0 && feof(input) != 0); check(fclose(input) == 0);
    return count;
}
static int stiffness_split(char *line, char **f) {
    f[0] = line;
    for (size_t j = 1; j < 4; ++j) { f[j] = strchr(f[j - 1], '\t'); if (f[j] == NULL) { return 0; } *f[j]++ = '\0'; }
    f[3][strcspn(f[3], "\r\n")] = '\0'; return 1;
}
static void test_stiffness(HMODULE dll) {
    static char lines[STIFF_ROWS][STIFF_WIDTH]; const size_t row_count = stiffness_read(lines); unsigned cases = 0;
    for (size_t r = 0; r < row_count; ++r) {
        char *f[4] = {NULL};
        if (lines[r][0] != 'C') { continue; }
        if (!stiffness_split(lines[r], f) || f[1] == NULL || f[2] == NULL || f[3] == NULL) { check(0); continue; }
        stiffness_case(dll, f[1], f[2], f[3], lines, row_count); ++cases;
    }
    check(cases == 6);
    /* bit equality with the C library for a solve, then invalid inputs */
    const double spans_data[] = {4, 2, 3, 1, 0, 1.5, 7, 0, 0, 5, 2, 3, 0}; const double codes[] = {2, 1, 0};
    static XLOPER12 ca[16]; static XLOPER12 cb[3]; XLOPER12 spans = multi(ca, spans_data, 13); XLOPER12 supports = multi(cb, codes, 3);
    const rm_beams_load load = {0, {1.5, 7, 0, 0}};
    const rm_beams_stiffness_span core[] = {{4, 2, 3, &load, 1}, {5, 2, 3, NULL, 0}}; const uint32_t nodes[] = {2, 1, 0};
    rm_beams_span_solution out[2] = {0}; double expected[16] = {0};
    const int32_t code = rm_beams_stiffness_solve(core, 2, nodes, 3, out, NULL); memcpy(expected, out, sizeof out);
    FARPROC address = symbol(dll, "xll_stiffness_solve"); XLOPER12 *(*solve)(XLOPER12 *, XLOPER12 *);
    memcpy((void *)&solve, (const void *)&address, sizeof solve);
    if (solve != NULL) { check(code == 0 && replay_equal(solve(&spans, &supports), code, expected, 16)); }
    const double bad[] = {3, 1, 0}; static XLOPER12 cc[3]; XLOPER12 bad_supports = multi(cc, bad, 3);
    const XLOPER12 *got = solve == NULL ? NULL : solve(&spans, &bad_supports);
    check(got != NULL && got->xltype == xltypeErr && got->val.err == xlerrNum);
}

typedef XLOPER12 *(*beam_check_fn)(double, double, double, double, double, double, double);

static void test_metadata(HMODULE dll) {
    XLOPER12 *(*kind_name)(double); XLOPER12 *(*version)(void);
    FARPROC address = symbol(dll, "xll_kind_name");
    memcpy((void *)&kind_name, (const void *)&address, sizeof kind_name);
    address = symbol(dll, "xll_version");
    memcpy((void *)&version, (const void *)&address, sizeof version);
    if (kind_name == NULL || version == NULL) { return; }
    for (uint32_t j = 0; j <= 16; ++j) { check(equal(kind_name((double)j), rm_beams_kind_name(j))); }
    check(equal(version(), rm_beams_version()));
    const double bad[] = {-1, 17, 0.5, NAN, INFINITY};
    for (size_t j = 0; j < sizeof bad / sizeof bad[0]; ++j) { check(kind_name(bad[j])->xltype == xltypeErr); }
}

static void check_beam_values(const XLOPER12 *got, const char *name, const double *want, size_t n) {
    check(got->xltype == xltypeMulti && got->val.array.rows == 1 && got->val.array.columns == 12);
    if (got->xltype != xltypeMulti) { return; }
    const int stress = strcmp(name, "stress") == 0;
    const size_t start = strcmp(name, "reactions") == 0 ? 0u : 5u;
    check(n == (stress ? 2u : 4u));
    for (size_t j = 0; j < n && j < 4; ++j) {
        size_t index = start + j;
        if (stress) { index = j == 0 ? 4u : 9u; }
        check(same_bits(got->val.array.lparray[index].val.num, want[j]));
    }
}

static int replay_beam_line(beam_check_fn whole, char *line) {
    char name[64]; int offset = 0;
    if (sscanf(line, "bits beam_check::%63s f64 case=%n", name, &offset) != 1 || offset == 0) { return 0; }
    char *text = NULL;
    const unsigned long k = strtoul(line + offset, &text, 10);
    check(text != line + offset && *text == ' ' && k <= 2);
    if (text == line + offset || *text != ' ' || k > 2) { return 0; }
    ++text;
    for (char *c = text; *c != '\0'; ++c) {
        if (*c == ' ') { *c = ','; }
        if (*c == '\n' || *c == '\r') { *c = '\0'; break; }
    }
    double want[256] = {0}; const size_t n = unhex(text, want);
    const double r = (double)k;
    const XLOPER12 *got = whole(10+r, 1, 0, 2.5+r, 2100+r, 3.25+r, 3+r);
    check_beam_values(got, name, want, n);
    return 1;
}

static void test_beam_check(HMODULE dll) {
    beam_check_fn whole;
    FARPROC address = symbol(dll, "xll_beam_check");
    memcpy((void *)&whole, (const void *)&address, sizeof whole);
    if (whole == NULL) { return; }
    FILE *input = fopen("tests/data/plain_api.txt", "r"); check(input != NULL);
    if (input == NULL) { return; }
    char line[1024]; unsigned count = 0;
    while (fgets(line, sizeof line, input) != NULL) { count += (unsigned)replay_beam_line(whole, line); }
    check(fclose(input) == 0 && count == 9);
    const XLOPER12 *zero = whole(10, 1, 0, 0, 2100, 3.25, 3);
    check(zero->xltype == xltypeMulti && equal(&zero->val.array.lparray[10], "") && zero->val.array.lparray[11].val.num == 0);
    check(whole(0, 1, 0, 1, 1, 1, 1)->xltype == xltypeErr);
    check(whole(10, 8, 0, 1, 1, 1, 1)->xltype == xltypeErr);
    check(whole(10, 0.5, 0, 1, 1, 1, 1)->xltype == xltypeErr);
}

int main(int argc, char **argv) {
    coverage(); test_replay_fields();
    if (argc < 3) { return 2; }
    wchar_t path[1024];
    if (MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, argv[1], -1, path, 1024) == 0) { return 2; }
    HMODULE dll = LoadLibraryW(path);
    if (dll == NULL) { (void)fprintf(stderr, "XLL load failed: %lu\n", GetLastError()); return 1; }
    int (*open_fn)(void); FARPROC address = symbol(dll, "xlAutoOpen"); memcpy((void *)&open_fn, (const void *)&address, sizeof open_fn);
    if (open_fn == NULL) { return 1; }
    check(open_fn() == 1);
    for (size_t i = 0; i < sizeof seen / sizeof seen[0]; ++i) { check(seen[i] == 1); }
    check(freed == 1);
#define RUN_TWO(name) test_##name(dll);
#define RUN_THREE(name) test_##name(dll);
#define RUN_U_TWO(name)
#define RUN_U_THREE(name)
#define RUN_U_FIVE(name)
#define RUN_FIVE(name)
#define RUN_MOVING_AT(name)
#define RUN_MOVING(name)
#define RUN_SEARCH(name)
#define RUN_ENDS(name)
#define RUN_CONT_AT(name)
#define RUN_CONT_EXT(name)
#define RUN_STIFF(name)
#define RUN_STIFF_AT(name)
#define RUN_LOADED_REACT(name)
#define RUN_LOADED_AT(name)
#define RUN_LOADED_EXT(name)
#define RUN_KIND_TEXT(name)
#define RUN_VERSION_TEXT(name)
#define RUN_CHECK(name)
#define RUN_BEAM_REACT(name)
#define UDF(name, id, shape, help) RUN_##shape(name)
#include "udf_list.h"
#undef UDF
    test_metadata(dll);
    test_beam_check(dll);
    test_uncertain(dll);
    test_replay_shapes(dll);
    check(docs_check(dll));
    test_extra(dll); test_stiffness(dll); replay(dll, argv[2]);
    reject_registration = 1; check(open_fn() == 0); check(freed == 2);
    reject_registration = 0; reject_callback = 1; check(open_fn() == 0); check(freed == 3);
    reject_callback = 0; reject_name = 1; check(open_fn() == 0); check(freed == 3);
    int (*close_fn)(void); address = symbol(dll, "xlAutoClose"); memcpy((void *)&close_fn, (const void *)&address, sizeof close_fn);
    if (close_fn != NULL) { check(close_fn() == 1); }
    XLOPER12 *(*info_fn)(const XLOPER12 *); address = symbol(dll, "xlAddInManagerInfo12"); memcpy((void *)&info_fn, (const void *)&address, sizeof info_fn);
    if (info_fn != NULL) {
        XLOPER12 action = {.val.num = 1, .xltype = xltypeNum};
        check(equal(info_fn(&action), "ricemath beams")); action.val.num = 2;
        check(info_fn(&action)->xltype == xltypeErr);
    }
    check(FreeLibrary(dll) != 0);
    (void)printf("XLL: %u UDFs, registration, bit equality and invalid inputs; %u failures\n", (unsigned)(sizeof rows / sizeof rows[0]), failures);
    return failures == 0 ? 0 : 1;
}
