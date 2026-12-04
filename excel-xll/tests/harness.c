#include <stddef.h>
#include <corecrt.h> // IWYU pragma: keep
#include <math.h>
#include <stdio.h>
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
#include "docs.c" // NOLINT(bugprone-suspicious-include): the fixed gate builds one harness translation unit.

/* Pin interface facts independently of the declarations used by the XLL. */
_Static_assert(xlfRegister == 149 && xlFree == 0x4000 && xlGetName == 0x4009 && xlCoerce == 0x4002,
               "Excel callback function numbers");
_Static_assert(xlerrNum == 36 && xlerrValue == 15, "Excel cell error codes");
_Static_assert(offsetof(XLOPER12, val.array.rows) == 8 && offsetof(XLOPER12, val.array.columns) == 12,
               "Windows x64 multi-value dimensions");
#define TYPE_TWO "QBB$"
#define TYPE_THREE "QBBB$"
#define TYPE_FIVE "QBBBBB$"
#define TYPE_MOVING_AT "QBBQQ$"
#define TYPE_MOVING "QBQQ$"
#define TYPE_SEARCH "QQBBQ$"
#define TYPE_ENDS "QQ$"
#define TYPE_CONT_AT "QQBBBB$"
#define TYPE_CONT_EXT "QQBB$"
#define UDF(name, id, shape, help) {"xll_" #name, "BEAMS." #id, TYPE_##shape, help},
static const struct { const char *proc, *name, *type, *help; } rows[] = {
#include "udf_list.h"
};
#undef UDF
static unsigned seen[sizeof rows / sizeof rows[0]];
static unsigned failures, freed;
static int reject_registration, reject_name, reject_callback;
static XCHAR module_name[] = {11, 'h','a','r','n','e','s','s','.','x','l','l'};
static void check(int ok) { if (!ok) { ++failures; } }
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
    if (function != xlfRegister || count < 11) { check(0); return 1; }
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
    check(args[4]->xltype == xltypeStr && args[4]->val.str[0] > 0);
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
#define TEST_FIVE(name)
#define TEST_MOVING_AT(name)
#define TEST_MOVING(name)
#define TEST_SEARCH(name)
#define TEST_ENDS(name)
#define TEST_CONT_AT(name)
#define TEST_CONT_EXT(name)
#define UDF(name, id, shape, help) TEST_##shape(name)
#include "udf_list.h"
#undef UDF
#include "replay.c" // NOLINT(bugprone-suspicious-include): the fixed gate builds one harness translation unit.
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
    influence[3] = 0; check(replay_equal(invoke(dll, "influence_deflection", FIVE, influence, 5), RM_BEAMS_INVALID_INPUT, expected, 0));
    search[0] = 0.5; check(replay_equal(invoke(dll, "search_extremes", SEARCH, search, 8), RM_BEAMS_INVALID_INPUT, expected, 0));
    continuous[9] = NAN; check(replay_equal(invoke(dll, "continuous_at", CONT_AT, continuous, 13), RM_BEAMS_INVALID_INPUT, expected, 0));
}
static void coverage(void) {
    const char *required[] = {"influence_reaction_a", "influence_reaction_b", "influence_shear", "influence_moment",
        "influence_deflection", "influence_slope", "moving_max_moment_at", "moving_max_moment", "search_extremes",
        "continuous_span_ends", "continuous_at", "continuous_extremes"};
    for (size_t j = 0; j < sizeof required / sizeof required[0]; ++j) {
        size_t row = 0; while (row < sizeof replay_rows / sizeof replay_rows[0] && strcmp(required[j], replay_rows[row].name) != 0) { ++row; }
        if (row == sizeof replay_rows / sizeof replay_rows[0]) { (void)fprintf(stderr, "Missing UDF row: rm_beams_%s\n", required[j]); check(0); }
    }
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
#define RUN_FIVE(name)
#define RUN_MOVING_AT(name)
#define RUN_MOVING(name)
#define RUN_SEARCH(name)
#define RUN_ENDS(name)
#define RUN_CONT_AT(name)
#define RUN_CONT_EXT(name)
#define UDF(name, id, shape, help) RUN_##shape(name)
#include "udf_list.h"
#undef UDF
    test_replay_shapes(dll);
    check(docs_check(dll));
    test_extra(dll); replay(dll, argv[2]);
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
