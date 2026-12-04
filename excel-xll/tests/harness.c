#include <stddef.h>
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

/* Pin interface facts independently of the declarations used by the XLL. */
_Static_assert(xlfRegister == 149 && xlFree == 0x4000 && xlGetName == 0x4009 && xlCoerce == 0x4002,
               "Excel callback function numbers");
_Static_assert(xlerrNum == 36 && xlerrValue == 15, "Excel cell error codes");
_Static_assert(offsetof(XLOPER12, val.array.rows) == 8 && offsetof(XLOPER12, val.array.columns) == 12,
               "Windows x64 multi-value dimensions");
#define TYPE_TWO "QBB$"
#define TYPE_THREE "QBBB$"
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
    if (function != xlfRegister || count < 12) { check(0); return 1; }
    size_t row = 0;
    while (row < sizeof rows / sizeof rows[0]) {
        if (equal(args[1], rows[row].proc)) { break; }
        ++row;
    }
    if (row == sizeof rows / sizeof rows[0]) { check(0); return 1; }
    ++seen[row];
    check(count == (strcmp(rows[row].type, TYPE_THREE) == 0 ? 13 : 12));
    check(equal(args[0], "harness.xll"));
    check(equal(args[2], rows[row].type) && equal(args[3], rows[row].name));
    check(equal(args[6], "ricemath beams") && args[5]->xltype == xltypeNum && args[5]->val.num == 1);
    check(equal(args[9], rows[row].help));
    check(equal(args[4], strcmp(rows[row].type, TYPE_THREE) == 0 ? "span,section,load_x" : "span,load_x"));
    if (reject_callback) { return 1; }
    out->xltype = reject_registration ? xltypeErr : xltypeNum;
    out->val.err = xlerrValue;
    return xlretSuccess;
}
static FARPROC symbol(HMODULE dll, const char *name) {
    FARPROC address = GetProcAddress(dll, name); check(address != NULL); return address;
}
static void check_result(int32_t code, const XLOPER12 *got, double expected) {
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
#define UDF(name, id, shape, help) TEST_##shape(name)
#include "udf_list.h"
#undef UDF
#include "replay.c"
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
    coverage();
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
#define UDF(name, id, shape, help) test_##name(dll);
#include "udf_list.h"
#undef UDF
    replay(dll, argv[2]);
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
