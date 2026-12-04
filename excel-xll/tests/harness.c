#include "xll_abi.h"
#include "ricemath_beams.h"
#include <math.h>
#include <stdio.h>
#include <string.h>

#define TYPE_TWO "QBB$"
#define TYPE_THREE "QBBB$"
#define UDF(name, id, shape, help) {"xll_" #name, "BEAMS." #id, TYPE_##shape},
static const struct { const char *proc, *name, *type; } rows[] = {
#include "udf_list.h"
};
#undef UDF
static unsigned seen[sizeof rows / sizeof rows[0]];
static unsigned failures, freed;
static int reject_registration;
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
        check(count == 0); out->xltype = xltypeStr; out->val.str = module_name; return xlretSuccess;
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
    check(equal(args[2], rows[row].type) && equal(args[3], rows[row].name));
    check(equal(args[6], "ricemath beams") && args[5]->xltype == xltypeNum && args[5]->val.num == 1);
    check(args[9]->xltype == xltypeStr && args[9]->val.str[0] > 0);
    out->xltype = reject_registration ? xltypeErr : xltypeNum;
    out->val.err = xlerrValue;
    return xlretSuccess;
}
static FARPROC symbol(HMODULE dll, const char *name) {
    FARPROC address = GetProcAddress(dll, name); check(address != NULL); return address;
}
#define TEST_TWO(name) do { \
    XLOPER12 *(*fn)(double, double); FARPROC udf_address = symbol(dll, "xll_" #name); \
    memcpy(&fn, &udf_address, sizeof fn); \
    if (fn != NULL) { \
        const double inputs[][2] = {{10, 3}, {10, 0}, {10, 10}, {0, 1}, {10, -1}, {10, 11}, {NAN, 1}, {10, INFINITY}}; \
        for (size_t j = 0; j < sizeof inputs / sizeof inputs[0]; ++j) { \
            double expected = 0; int32_t code = rm_beams_##name(inputs[j][0], inputs[j][1], &expected, NULL); \
            XLOPER12 *got = fn(inputs[j][0], inputs[j][1]); \
            check(code == 0 ? got->xltype == xltypeNum && memcmp(&got->val.num, &expected, sizeof expected) == 0 : got->xltype == xltypeErr && got->val.err == xlerrNum); \
        } \
    } \
} while (0)
#define TEST_THREE(name) do { \
    XLOPER12 *(*fn)(double, double, double); FARPROC udf_address = symbol(dll, "xll_" #name); \
    memcpy(&fn, &udf_address, sizeof fn); \
    if (fn != NULL) { \
        const double inputs[][3] = {{10, 4, 3}, {10, 4, 4}, {10, 0, 0}, {10, 10, 10}, {0, 1, 1}, {10, -1, 3}, {10, 4, 11}, {10, NAN, 1}}; \
        for (size_t j = 0; j < sizeof inputs / sizeof inputs[0]; ++j) { \
            double expected = 0; int32_t code = rm_beams_##name(inputs[j][0], inputs[j][1], inputs[j][2], &expected, NULL); \
            XLOPER12 *got = fn(inputs[j][0], inputs[j][1], inputs[j][2]); \
            check(code == 0 ? got->xltype == xltypeNum && memcmp(&got->val.num, &expected, sizeof expected) == 0 : got->xltype == xltypeErr && got->val.err == xlerrNum); \
        } \
    } \
} while (0)
int main(int argc, char **argv) {
    if (argc < 2) { return 2; }
    wchar_t path[1024];
    if (MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, argv[1], -1, path, 1024) == 0) { return 2; }
    HMODULE dll = LoadLibraryW(path);
    if (dll == NULL) { (void)fprintf(stderr, "XLL load failed: %lu\n", GetLastError()); return 1; }
    int (*open_fn)(void); FARPROC address = symbol(dll, "xlAutoOpen"); memcpy(&open_fn, &address, sizeof open_fn);
    if (open_fn == NULL) { return 1; }
    check(open_fn() == 1);
    for (size_t i = 0; i < sizeof seen / sizeof seen[0]; ++i) { check(seen[i] == 1); }
    check(freed == 1);
#define UDF(name, id, shape, help) TEST_##shape(name);
#include "udf_list.h"
#undef UDF
    reject_registration = 1; check(open_fn() == 0);
    int (*close_fn)(void); address = symbol(dll, "xlAutoClose"); memcpy(&close_fn, &address, sizeof close_fn);
    if (close_fn != NULL) { check(close_fn() == 1); }
    XLOPER12 *(*info_fn)(XLOPER12 *); address = symbol(dll, "xlAddInManagerInfo12"); memcpy(&info_fn, &address, sizeof info_fn);
    if (info_fn != NULL) {
        XLOPER12 action = {.val.num = 1, .xltype = xltypeNum};
        check(equal(info_fn(&action), "ricemath beams")); action.val.num = 2;
        check(info_fn(&action)->xltype == xltypeErr);
    }
    check(FreeLibrary(dll) != 0);
    (void)printf("XLL: %u UDFs, registration, bit equality and invalid inputs; %u failures\n", (unsigned)(sizeof rows / sizeof rows[0]), failures);
    return failures == 0 ? 0 : 1;
}
