/* Own interface declarations, for 64-bit Windows only. No SDK header is used. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <stddef.h>
#include <stdint.h>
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
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char reserved[24];
    } val;
    uint32_t xltype;
};
/* The largest reference alternative occupies 24 bytes; the type follows it.
 * Eight-byte union alignment rounds 24 + 4 bytes up to 32. */
_Static_assert(sizeof(void *) == 8, "64-bit pointers");
_Static_assert(sizeof(XCHAR) == 2, "UTF-16 code units");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "Excel12 type offset");
_Static_assert(sizeof(XLOPER12) == 32, "Excel12 operand size");
enum {
    xltypeNum = 0x0001, xltypeStr = 0x0002, xltypeErr = 0x0010,
    xltypeMulti = 0x0040, xltypeMissing = 0x0080, xltypeNil = 0x0100, xlbitDLLFree = 0x4000,
    xlerrValue = 15, xlerrNum = 36, xlretSuccess = 0,
    xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial | 2,
    xlGetName = xlSpecial | 9, xlfRegister = 149
};
#endif
