/* Executable Excel host: registration and scalar ABI checks, without Excel. */
#include <stdio.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include <errhandlingapi.h>
#include <stringapiset.h>
#include <winnls.h>
#include <winnt.h>
#include "xll_abi.h"
#include <math.h>
#include <stdlib.h>
#include "ricemath_stability.h"
#include "ricemath_stability_uncertain.h"
#include "udf_u_shapes.h"

static unsigned registrations;
static unsigned failures;
static unsigned seen[41];
static int reject_registration;
static const char *const names[] = {
#define UDF(name, id, shape, inputs, help) "STABILITY." #id,
#include "udf_list.h"
#undef UDF
#define UUDF(name, id, shape, outs, inputs, help) "STABILITY." #id "_U",
#include "udf_u_list.h"
#undef UUDF
};
static const char *const types[] = {
#define S1_TYPE "QB$"
#define S2_TYPE "QBB$"
#define S3_TYPE "QBBB$"
#define S4_TYPE "QBBBB$"
#define S5_TYPE "QBBBBB$"
#define S6_TYPE "QBBBBBB$"
#define S8_TYPE "QBBBBBBBB$"
#define P1_TYPE S1_TYPE
#define P2_TYPE S2_TYPE
#define UDF(name, id, shape, inputs, help) shape##_TYPE,
#include "udf_list.h"
#undef UDF
#define UUDF(name, id, shape, outs, inputs, help) shape##_TYPE,
#include "udf_u_list.h"
#undef UUDF
};
static int matches(const XLOPER12 *value, const char *text)
{
    size_t length = strlen(text);
    if (value->xltype != xltypeStr || value->val.str == NULL ||
        (size_t)value->val.str[0] != length) { return 0; }
    for (size_t index = 0; index < length; ++index) {
        if (value->val.str[index + 1] != (XCHAR)(unsigned char)text[index]) { return 0; }
    }
    return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int function, int count,
                                           XLOPER12 **args, XLOPER12 *result);
int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result)
{
    static XCHAR module[] = {4, 't', 'e', 's', 't'};
    if (function == xlGetName && count == 0 && result != NULL) {
        result->xltype = xltypeStr; result->val.str = module; return xlretSuccess;
    }
    if (function == xlFree) { return xlretSuccess; }
    if (function == xlCoerce && count >= 1 && result != NULL && args != NULL) {
        *result = *args[0]; return xlretSuccess;
    }
    if (function != xlfRegister || count != 10 || args == NULL || result == NULL) {
        ++failures; return 1;
    }
    ++registrations;
    for (size_t index = 0; index < sizeof(names) / sizeof(*names); ++index) {
        if (!matches(args[3], names[index])) { continue; }
        if (!matches(args[2], types[index]) ||
            !matches(args[6], "ricemath stability")) { ++failures; }
        ++seen[index];
        result->xltype = xltypeNum; result->val.num = (double)registrations;
        return reject_registration;
    }
    ++failures; return 1;
}
static void check(int success, const char *expression)
{
    if (success == 0) { ++failures; fprintf(stderr, "failed: %s\n", expression); }
}
#define CHECK(call) check((call), #call)
static uint64_t bits(double value)
{
    uint64_t representation = 0;
    memcpy(&representation, &value, sizeof(representation)); return representation;
}
#define S1_ARGS double
#define S2_ARGS S1_ARGS, double
#define S3_ARGS S2_ARGS, double
#define S4_ARGS S3_ARGS, double
#define S5_ARGS S4_ARGS, double
#define S6_ARGS S5_ARGS, double
#define S8_ARGS S6_ARGS, double, double
#define P1_ARGS S1_ARGS
#define P2_ARGS S2_ARGS
#define TEST_UDF(name, shape, good, bad, core) \
static void test_##name(HMODULE module) { \
    typedef XLOPER12 *(*Function)(shape##_ARGS); Function function = NULL; \
    FARPROC address = GetProcAddress(module, "xll_" #name); \
    _Static_assert(sizeof(function) == sizeof(address), "function pointer ABI"); \
    memcpy((void *)&function, (const void *)&address, sizeof(function)); CHECK(function != NULL); \
    if (function == NULL) { return; } \
    double expected = 0.0; CHECK((core) == 0); \
    const XLOPER12 *value = function good; CHECK(value != NULL); if (value == NULL) { return; } \
    CHECK(value->xltype == xltypeNum); CHECK(bits(value->val.num) == bits(expected)); \
    value = function bad; CHECK(value != NULL); if (value == NULL) { return; } \
    CHECK(value->xltype == xltypeErr && value->val.err == xlerrNum); \
}
TEST_UDF(euler_load, S3, (200000, 100, 300), (-1, 100, 300),
         rm_stability_euler_load(200000, 100, 300, &expected, NULL))
TEST_UDF(euler_stress, S2, (200000, 100), (-1, 100),
         rm_stability_euler_stress(200000, 100, &expected, NULL))
TEST_UDF(euler_slenderness, S2, (200000, 100), (-1, 100),
         rm_stability_euler_slenderness(200000, 100, &expected, NULL))
TEST_UDF(secant_max_stress, S4, (10, 200000, 100, 0.1), (-1, 200000, 100, 0.1),
         rm_stability_secant_max_stress(10, 200000, 100, 0.1, &expected, NULL))
TEST_UDF(secant_yield_stress, S4, (250e6, 200e9, 80.0, 0.1), (-1, 200e9, 80.0, 0.1),
         rm_stability_secant_yield_stress(250e6, 200e9, 80.0, 0.1, &expected, NULL))
TEST_UDF(k_braced, S2, (1.0, 2.0), (-1, 2.0), rm_stability_k_braced(1.0, 2.0, &expected, NULL))
TEST_UDF(k_sway, S2, (1.0, 2.0), (-1, 2.0), rm_stability_k_sway(1.0, 2.0, &expected, NULL))
TEST_UDF(amplification_uniform_load, S1, (0.5), (-1),
         rm_stability_amplification_uniform_load(0.5, &expected, NULL))
TEST_UDF(amplification_point_load, S1, (0.5), (-1),
         rm_stability_amplification_point_load(0.5, &expected, NULL))
TEST_UDF(amplification_end_moments, S2, (0.5, 0.5), (-1, 0.5),
         rm_stability_amplification_end_moments(0.5, 0.5, &expected, NULL))
TEST_UDF(johnson_transition, S2, (250e6, 200e9), (-1, 200e9),
         rm_stability_johnson_transition(250e6, 200e9, &expected, NULL))
TEST_UDF(johnson_stress, S3, (250e6, 200e9, 60.0), (-1, 200e9, 60.0),
         rm_stability_johnson_stress(250e6, 200e9, 60.0, &expected, NULL))
TEST_UDF(rankine_stress, S3, (250e6, 200e9, 60.0), (-1, 200e9, 60.0),
         rm_stability_rankine_stress(250e6, 200e9, 60.0, &expected, NULL))
TEST_UDF(ltb_moment, S8, (200e9, 77e9, 1e-6, 1e-8, 1e-9, 4.0, 1.0, 1.0),
         (-1, 77e9, 1e-6, 1e-8, 1e-9, 4.0, 1.0, 1.0),
         rm_stability_ltb_moment(200e9, 77e9, 1e-6, 1e-8, 1e-9, 4.0, 1.0, 1.0, &expected, NULL))
TEST_UDF(ltb_length, S6, (200e9, 77e9, 1e-6, 1e-8, 1e-9, 1e4), (-1, 77e9, 1e-6, 1e-8, 1e-9, 1e4),
         rm_stability_ltb_length(200e9, 77e9, 1e-6, 1e-8, 1e-9, 1e4, &expected, NULL))
TEST_UDF(plate_critical_stress, S5, (4.0, 200e9, 0.3, 0.01, 0.5), (-1, 200e9, 0.3, 0.01, 0.5),
         rm_stability_plate_critical_stress(4.0, 200e9, 0.3, 0.01, 0.5, &expected, NULL))
TEST_UDF(torsional_load, S6, (200e9, 77e9, 1e-8, 1e-9, 3.0, 0.1), (-1, 77e9, 1e-8, 1e-9, 3.0, 0.1),
         rm_stability_torsional_load(200e9, 77e9, 1e-8, 1e-9, 3.0, 0.1, &expected, NULL))
TEST_UDF(flexural_torsional_symmetric, S3, (1e6, 2e6, 0.8), (-1, 2e6, 0.8),
         rm_stability_flexural_torsional_symmetric(1e6, 2e6, 0.8, &expected, NULL))
TEST_UDF(flexural_torsional_load, S6, (1e6, 2e6, 3e6, 0.01, 0.02, 0.1), (-1, 2e6, 3e6, 0.01, 0.02, 0.1),
         rm_stability_flexural_torsional_load(1e6, 2e6, 3e6, 0.01, 0.02, 0.1, &expected, NULL))
#define TEST_PAIR(name, shape, good, bad, core) \
static void test_##name(HMODULE module) { \
    typedef XLOPER12 *(*Function)(shape##_ARGS); Function function = NULL; \
    FARPROC address = GetProcAddress(module, "xll_" #name); \
    _Static_assert(sizeof(function) == sizeof(address), "function pointer ABI"); \
    memcpy((void *)&function, (const void *)&address, sizeof(function)); CHECK(function != NULL); \
    if (function == NULL) { return; } \
    double expected[2] = {0.0, 0.0}; CHECK((core) == 0); \
    const XLOPER12 *value = function good; CHECK(value != NULL); if (value == NULL) { return; } \
    CHECK(value->xltype == xltypeMulti && value->val.array.rows == 1 && \
          value->val.array.columns == 2 && value->val.array.lparray != NULL); \
    if (value->xltype == xltypeMulti && value->val.array.lparray != NULL) { \
        CHECK(value->val.array.lparray[0].xltype == xltypeNum); \
        CHECK(value->val.array.lparray[1].xltype == xltypeNum); \
        CHECK(bits(value->val.array.lparray[0].val.num) == bits(expected[0])); \
        CHECK(bits(value->val.array.lparray[1].val.num) == bits(expected[1])); \
    } \
    value = function bad; CHECK(value != NULL); if (value == NULL) { return; } \
    CHECK(value->xltype == xltypeErr && value->val.err == xlerrNum); \
}
TEST_PAIR(plate_k_compression, P1, (1.5), (-1),
          rm_stability_plate_k_compression(1.5, &expected[0], &expected[1], NULL))
TEST_PAIR(plate_k_biaxial, P2, (1.5, 0.5), (-1, 0.5),
          rm_stability_plate_k_biaxial(1.5, 0.5, &expected[0], &expected[1], NULL))
/* The fixed gate compiles only this translation unit. */
#define XLL_TEST_FILE(name) #name
#include XLL_TEST_FILE(replay.inc)
#include XLL_TEST_FILE(docs.inc)
#undef XLL_TEST_FILE
static void test_lifecycle(HMODULE module)
{
    typedef int (*CloseFunction)(void);
    typedef XLOPER12 *(*InfoFunction)(const XLOPER12 *);
    CloseFunction close = NULL;
    InfoFunction info = NULL;
    FARPROC close_address = GetProcAddress(module, "xlAutoClose");
    FARPROC info_address = GetProcAddress(module, "xlAddInManagerInfo12");
    memcpy((void *)&close, (const void *)&close_address, sizeof(close));
    memcpy((void *)&info, (const void *)&info_address, sizeof(info));
    CHECK(close != NULL); CHECK(info != NULL);
    if (close != NULL) { CHECK(close() == 1); }
    if (info == NULL) { return; }
    XLOPER12 action = {.val.num = 1, .xltype = xltypeNum};
    CHECK(matches(info(&action), "ricemath stability"));
    action.val.num = 2;
    const XLOPER12 *value = info(&action);
    CHECK(value->xltype == xltypeErr && value->val.err == xlerrValue);
    value = info(NULL);
    CHECK(value->xltype == xltypeErr && value->val.err == xlerrValue);
}
int main(int argc, char **argv)
{
    if (argc < 2) { return 2; }
    WCHAR path[1024];
    if (MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, argv[1], -1,
                            path, (int)(sizeof(path) / sizeof(*path))) == 0) { return 2; }
    HMODULE module = LoadLibraryW(path);
    if (module == NULL) { fprintf(stderr, "LoadLibraryW: %lu\n", GetLastError()); return 2; }
    typedef int (*AutoFunction)(void);
    AutoFunction open = NULL;
    FARPROC open_address = GetProcAddress(module, "xlAutoOpen");
    _Static_assert(sizeof(open) == sizeof(open_address), "function pointer ABI");
    memcpy((void *)&open, (const void *)&open_address, sizeof(open)); CHECK(open != NULL);
    if (open != NULL) { CHECK(open() == 1); }
    CHECK(registrations == 41);
    replay_file(module, argc > 2 ? argv[2] : NULL);
    for (size_t index = 0; index < sizeof(seen) / sizeof(*seen); ++index) { CHECK(seen[index] == 1); }
    test_euler_load(module); test_euler_stress(module);
    test_euler_slenderness(module); test_secant_max_stress(module);
    test_secant_yield_stress(module); test_k_braced(module); test_k_sway(module);
    test_amplification_uniform_load(module); test_amplification_point_load(module);
    test_amplification_end_moments(module); test_johnson_transition(module);
    test_johnson_stress(module); test_rankine_stress(module);
    test_ltb_moment(module); test_ltb_length(module); test_plate_critical_stress(module);
    test_torsional_load(module); test_flexural_torsional_symmetric(module);
    test_flexural_torsional_load(module); test_plate_k_compression(module);
    test_plate_k_biaxial(module);
    test_lifecycle(module);
    test_docs(module);
    test_uncertain(module, argc > 3 ? argv[3] : NULL);
    reject_registration = 1;
    if (open != NULL) { CHECK(open() == 0); }
    CHECK(FreeLibrary(module) != 0);
    printf("XLL: %u registrations, 41 UDFs, %u failures\n", registrations, failures);
    return failures == 0 ? 0 : 1;
}
