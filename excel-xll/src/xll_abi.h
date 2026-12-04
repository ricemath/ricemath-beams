#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
/* Own interface declarations, Windows x64 only; no SDK header is used.
 * The largest union member is the single-reference value: a 2-byte count,
 * 2 bytes of alignment padding and four 4-byte coordinates, rounded to 24 by pointer/double alignment.
 * The 4-byte type follows at 24; 8-byte alignment rounds the object to 32.
 */
#include <stddef.h>
#include <stdint.h>
#include <windows.h>
#ifndef _WIN64
#error This XLL requires 64-bit Windows
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t integer;
        struct { XLOPER12 *lparray; int32_t rows, columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
};
_Static_assert(sizeof(XLOPER12) == 32, "Windows x64 XLOPER12 size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "Windows x64 XLOPER12 type offset");
_Static_assert(sizeof(void *) == 8, "Windows x64 pointer size");
enum { xltypeNum = 1, xltypeStr = 2, xltypeBool = 4, xltypeRef = 8,
       xltypeErr = 16, xltypeMulti = 64, xltypeMissing = 128,
       xltypeNil = 256, xltypeSRef = 1024, xltypeInt = 2048,
       xlbitXLFree = 4096, xlbitDLLFree = 16384,
       xlerrValue = 15, xlerrNum = 36, xlretSuccess = 0,
       xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial | 2,
       xlGetName = xlSpecial | 9, xlfRegister = 149 };
typedef int (WINAPI *XllCallback)(int, int, XLOPER12 **, XLOPER12 *);
#endif
