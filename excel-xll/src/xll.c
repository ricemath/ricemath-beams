#include <stddef.h>
#include <corecrt.h>
#include <string.h>
#include <stdint.h>
#include "xll_abi.h"
#include "ricemath_beams.h"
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
#define UDF(name, id, shape, help) shape(name)
#include "udf_list.h"
#undef UDF
#define TYPE_TWO "QBB$"
#define TYPE_THREE "QBBB$"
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
    const int three = strcmp(rows[row].type, TYPE_THREE) == 0;
    const char *texts[] = {rows[row].proc, rows[row].type, rows[row].name, rows[row].args,
        "", "ricemath beams", "", "", rows[row].help,
        "Span length, finite and greater than zero, in consistent length units.",
        three ? "Section position from A, finite and in [0, span], in length units." :
                "Load position from A, finite and in [0, span], in length units.",
        "Load position from A, finite and in [0, span], in length units."};
    XLOPER12 values[12] = {0};
    XLOPER12 *args[13] = {module};
    XLOPER12 registered = {0};
    XCHAR buffers[12][256];
    for (size_t i = 0; i < 12; ++i) { string_value(&values[i], buffers[i], texts[i]);
        if (i == 4) { values[i].xltype = xltypeNum; values[i].val.num = 1; }
        args[i + 1] = &values[i]; }
    const int status = Excel12v(xlfRegister, &registered, three ? 13 : 12, args);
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
