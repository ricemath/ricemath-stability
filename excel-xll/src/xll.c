/* Native Excel adapter: the mechanics remain in the C library. */
#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include <math.h>
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include "xll_abi.h"
#include "ricemath_stability.h"
#include "ricemath_stability_uncertain.h" // IWYU pragma: keep
#include "udf_u_shapes.h" // IWYU pragma: keep
typedef int (WINAPI *ExcelCallback)(int, int, XLOPER12 **, XLOPER12 *);
static ExcelCallback excel;
/* Excel12v exposes result first; the host callback takes result last. */
static int Excel12v(int function, XLOPER12 *answer, int count, XLOPER12 **args)
{
    return excel(function, count, args, answer);
}
static _Thread_local XLOPER12 result;
static _Thread_local XCHAR manager[64];
static XLOPER12 *finish(int32_t code, double value)
{
    int32_t kind = rm_stability_error_kind(code);
    result.xltype = code == 0 ? xltypeNum : xltypeErr;
    if (code == 0) { result.val.num = value; }
    else { result.val.err = kind == RM_STABILITY_INVALID_INPUT ||
             kind == RM_STABILITY_NOT_FINITE ? xlerrNum : xlerrValue; }
    return &result;
}
#define S1_ARGS double a
#define S2_ARGS S1_ARGS, double b
#define S3_ARGS S2_ARGS, double c
#define S4_ARGS S3_ARGS, double d
#define S5_ARGS S4_ARGS, double e
#define S6_ARGS S5_ARGS, double f
#define S8_ARGS S6_ARGS, double g, double h
#define P1_ARGS S1_ARGS
#define P2_ARGS S2_ARGS
#define S1_CALL a
#define S2_CALL S1_CALL, b
#define S3_CALL S2_CALL, c
#define S4_CALL S3_CALL, d
#define S5_CALL S4_CALL, e
#define S6_CALL S5_CALL, f
#define S8_CALL S6_CALL, g, h
#define P1_CALL S1_CALL
#define P2_CALL S2_CALL
#define S1_TYPE "QB$"
#define S2_TYPE "QBB$"
#define S3_TYPE "QBBB$"
#define S4_TYPE "QBBBB$"
#define S5_TYPE "QBBBBB$"
#define S6_TYPE "QBBBBBB$"
#define S8_TYPE "QBBBBBBBB$"
#define P1_TYPE S1_TYPE
#define P2_TYPE S2_TYPE
#define SHAPE_HELPER(shape) \
    static XLOPER12 *call_##shape(int32_t (*function)(shape##_ARGS, double *, rm_stability_error_detail *), shape##_ARGS) { \
        double value = 0; int32_t code = function(shape##_CALL, &value, NULL); \
        return finish(code, value); }
SHAPE_HELPER(S1)
SHAPE_HELPER(S2)
SHAPE_HELPER(S3)
SHAPE_HELPER(S4)
SHAPE_HELPER(S5)
SHAPE_HELPER(S6)
SHAPE_HELPER(S8)
static _Thread_local XLOPER12 pair[2];
static XLOPER12 *finish_pair(int32_t code, const double *values)
{
    if (code != 0) { return finish(code, 0); }
    for (size_t i = 0; i < 2; ++i) { pair[i].xltype = xltypeNum; pair[i].val.num = values[i]; }
    result.xltype = xltypeMulti;
    result.val.array.lparray = pair; result.val.array.rows = 1; result.val.array.columns = 2;
    return &result;
}
#define PAIR_HELPER(shape) \
    static XLOPER12 *call_##shape(int32_t (*function)(shape##_ARGS, double *, double *, rm_stability_error_detail *), shape##_ARGS) { \
        double values[2] = {0}; int32_t code = function(shape##_CALL, &values[0], &values[1], NULL); \
        return finish_pair(code, values); }
PAIR_HELPER(P1)
PAIR_HELPER(P2)
#define UDF(name, id, shape, inputs, help) \
    __declspec(dllexport) XLOPER12 *xll_##name(shape##_ARGS); \
    XLOPER12 *xll_##name(shape##_ARGS) { return call_##shape(rm_stability_##name, shape##_CALL); }
#include "udf_list.h"
#undef UDF
/* Uncertain forms: one row of value, std_dev, note for each output. A NaN value (an unavailable
 * output) is shown as #NUM!. The correlation operand is a square range, or missing for none. */
typedef int32_t (*Propagate)(const double *, const double *, const double *, double *, double *,
                             int32_t *, double *, rm_stability_error_detail *);
static _Thread_local XLOPER12 cells[6];
static void number_cell(XLOPER12 *cell, double value)
{
    if (isnan(value)) { cell->xltype = xltypeErr; cell->val.err = xlerrNum; }
    else { cell->xltype = xltypeNum; cell->val.num = value; }
}
/* Returns 0 for a bad operand, 1 for no matrix and 2 for a matrix in the array. */
static int read_correlation(const XLOPER12 *operand, size_t count, double *matrix)
{
    if (operand == NULL || operand->xltype == xltypeMissing || operand->xltype == xltypeNil) { return 1; }
    if (operand->xltype != xltypeMulti || operand->val.array.lparray == NULL ||
        operand->val.array.rows < 0 || operand->val.array.columns < 0 ||
        (size_t)operand->val.array.rows != count || (size_t)operand->val.array.columns != count) { return 0; }
    for (size_t index = 0; index < count * count; ++index) {
        const XLOPER12 *cell = &operand->val.array.lparray[index];
        if (cell->xltype != xltypeNum) { return 0; }
        matrix[index] = cell->val.num;
    }
    return 2;
}
static XLOPER12 *call_uncertain(Propagate function, size_t inputs, size_t outputs,
                                const double *values, const double *sds, const XLOPER12 *operand)
{
    double matrix[36] = {0};
    double out_value[2] = {0}; double out_sd[2] = {0}; int32_t out_note[2] = {0};
    int mode = read_correlation(operand, inputs, matrix);
    if (mode == 0) { result.xltype = xltypeErr; result.val.err = xlerrValue; return &result; }
    int32_t code = function(values, sds, mode == 2 ? matrix : NULL, out_value, out_sd, out_note, NULL, NULL);
    if (code != 0) { return finish(code, 0); }
    for (size_t index = 0; index < outputs; ++index) {
        number_cell(&cells[3 * index], out_value[index]);
        number_cell(&cells[3 * index + 1], out_sd[index]);
        number_cell(&cells[3 * index + 2], (double)out_note[index]);
    }
    result.xltype = xltypeMulti;
    result.val.array.lparray = cells; result.val.array.rows = (int32_t)outputs; result.val.array.columns = 3;
    return &result;
}
#define UUDF(name, id, shape, outs, inputs, help) \
    __declspec(dllexport) XLOPER12 *xll_##name##_u(shape##_ARGS); \
    XLOPER12 *xll_##name##_u(shape##_ARGS) { \
        const double values[shape##_COUNT] = {shape##_VLIST}; \
        const double sds[shape##_COUNT] = {shape##_SLIST}; \
        return call_uncertain(rm_stability_##name##_propagate, shape##_COUNT, outs, values, sds, corr); }
#include "udf_u_list.h"
#undef UUDF
struct Registration { const char *procedure; const char *type; const char *name;
                      const char *inputs; const char *help; };
static const struct Registration registrations[] = {
#define UDF(name, id, shape, inputs, help) {"xll_" #name, shape##_TYPE, "STABILITY." #id, inputs, help},
#include "udf_list.h"
#undef UDF
#define UUDF(name, id, shape, outs, inputs, help) {"xll_" #name "_u", shape##_TYPE, "STABILITY." #id "_U", inputs, help},
#include "udf_u_list.h"
#undef UUDF
};
static int string_operand(XLOPER12 *operand, XCHAR *buffer, size_t capacity, const char *text)
{
    size_t length = strlen(text);
    if (length >= capacity || length > UINT16_MAX) { return 0; }
    buffer[0] = (XCHAR)length;
    for (size_t index = 0; index < length; ++index) {
        buffer[index + 1] = (XCHAR)(unsigned char)text[index];
    }
    operand->xltype = xltypeStr; operand->val.str = buffer; return 1;
}
static int register_one(XLOPER12 *module, const struct Registration *row)
{
    const char *texts[] = {row->procedure, row->type, row->name, row->inputs,
                          "ricemath stability", "", "", row->help};
    XCHAR buffers[8][256];
    XLOPER12 strings[8] = {0};
    XLOPER12 macro_type = {.val.num = 1, .xltype = xltypeNum};
    XLOPER12 answer = {0};
    for (size_t index = 0; index < sizeof(texts) / sizeof(*texts); ++index) {
        if (!string_operand(&strings[index], buffers[index], 256, texts[index])) { return 0; }
    }
    XLOPER12 *args[] = {module, &strings[0], &strings[1], &strings[2], &strings[3],
                       &macro_type, &strings[4], &strings[5], &strings[6], &strings[7]};
    return Excel12v(xlfRegister, &answer, 10, args) == xlretSuccess && answer.xltype == xltypeNum;
}
__declspec(dllexport) int xlAutoOpen(void);
int xlAutoOpen(void)
{
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    _Static_assert(sizeof(excel) == sizeof(address), "callback pointer ABI");
    memcpy((void *)&excel, (const void *)&address, sizeof(excel));
    if (excel == NULL) { return 0; }
    XLOPER12 module = {0};
    if (Excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int success = 1;
    for (size_t index = 0; index < sizeof(registrations) / sizeof(*registrations); ++index) {
        if (!register_one(&module, &registrations[index])) { success = 0; break; }
    }
    XLOPER12 *args[] = {&module};
    if (Excel12v(xlFree, NULL, 1, args) != xlretSuccess) { success = 0; }
    return success;
}
__declspec(dllexport) int xlAutoClose(void);
int xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *xlAddInManagerInfo12(const XLOPER12 *action);
XLOPER12 *xlAddInManagerInfo12(const XLOPER12 *action)
{
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1) {
        result.xltype = xltypeErr; result.val.err = xlerrValue; return &result;
    }
    if (!string_operand(&result, manager, sizeof(manager) / sizeof(*manager), "ricemath stability")) {
        result.xltype = xltypeErr; result.val.err = xlerrValue;
    }
    return &result;
}
