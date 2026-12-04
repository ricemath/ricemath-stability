/* Executable Excel host: registration and scalar ABI checks, without Excel. */
#include <stdio.h>
#include <string.h>
#include <windows.h>
#include "xll_abi.h"
#include "ricemath_stability.h"

static unsigned registrations;
static unsigned failures;
static unsigned seen[4];
static int reject_registration;
static const char *const names[] = {
    "STABILITY.EULER_LOAD", "STABILITY.EULER_STRESS",
    "STABILITY.EULER_SLENDERNESS", "STABILITY.SECANT_MAX_STRESS"
};
static const char *const types[] = {"QBBB$", "QBB$", "QBB$", "QBBBB$"};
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
__declspec(dllexport) int WINAPI MdCallBack12(int function, XLOPER12 *result,
                                           int count, XLOPER12 **args);
int WINAPI MdCallBack12(int function, XLOPER12 *result, int count, XLOPER12 **args)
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
#define CHECK(call) do { if (!(call)) { ++failures; fprintf(stderr, "failed: %s\n", #call); } } while (0)
#define TEST_UDF(name, signature, good, bad, core) do { \
    typedef XLOPER12 *(*Function) signature; Function function = NULL; \
    FARPROC address = GetProcAddress(module, "xll_" #name); \
    _Static_assert(sizeof(function) == sizeof(address), "function pointer ABI"); \
    memcpy(&function, &address, sizeof(function)); CHECK(function != NULL); \
    if (function != NULL) { double expected = 0.0; CHECK((core) == 0); \
        XLOPER12 *value = function good; CHECK(value->xltype == xltypeNum); \
        CHECK(memcmp(&value->val.num, &expected, sizeof(expected)) == 0); \
        value = function bad; CHECK(value->xltype == xltypeErr && value->val.err == xlerrNum); } \
} while (0)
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
    memcpy(&open, &open_address, sizeof(open)); CHECK(open != NULL);
    if (open != NULL) { CHECK(open() == 1); }
    CHECK(registrations == 4);
    for (size_t index = 0; index < sizeof(seen) / sizeof(*seen); ++index) { CHECK(seen[index] == 1); }
    TEST_UDF(euler_load, (double, double, double), (200000, 100, 300), (-1, 100, 300),
             rm_stability_euler_load(200000, 100, 300, &expected, NULL));
    TEST_UDF(euler_stress, (double, double), (200000, 100), (-1, 100),
             rm_stability_euler_stress(200000, 100, &expected, NULL));
    TEST_UDF(euler_slenderness, (double, double), (200000, 100), (-1, 100),
             rm_stability_euler_slenderness(200000, 100, &expected, NULL));
    TEST_UDF(secant_max_stress, (double, double, double, double), (10, 200000, 100, 0.1), (-1, 200000, 100, 0.1),
             rm_stability_secant_max_stress(10, 200000, 100, 0.1, &expected, NULL));
    reject_registration = 1;
    if (open != NULL) { CHECK(open() == 0); }
    CHECK(FreeLibrary(module) != 0);
    printf("XLL: %u registrations, four scalar UDFs, %u failures\n", registrations, failures);
    return failures == 0 ? 0 : 1;
}
