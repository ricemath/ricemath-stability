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
#include "udf_u_shapes.h" // IWYU pragma: keep

static unsigned registrations;
static unsigned failures;
static unsigned seen[61];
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

/* Uncertain forms: every call through the worksheet function is compared with the core. */
struct UncertainEntry {
    const char *name; size_t inputs; size_t outputs;
    XLOPER12 *(*call)(HMODULE, const double *, const double *, const XLOPER12 *);
    int32_t (*core)(const double *, const double *, const double *, double *, double *, int32_t *,
                    double *, rm_stability_error_detail *);
    int32_t (*plain)(const double *, double *);
};
#define UUDF(name, id, shape, outs, inputs, help) \
static XLOPER12 *call_u_##name(HMODULE module, const double *v, const double *s, const XLOPER12 *corr) { \
    typedef XLOPER12 *(*Function)(shape##_PARAMS); Function function = NULL; \
    FARPROC address = GetProcAddress(module, "xll_" #name "_u"); \
    _Static_assert(sizeof(function) == sizeof(address), "function pointer ABI"); \
    memcpy((void *)&function, (const void *)&address, sizeof(function)); \
    return function == NULL ? NULL : function(shape##_UCALL, corr); } \
static int32_t plain_u_##name(const double *v, double *p) { \
    return rm_stability_##name(shape##_VCALL, OUTS##outs, NULL); }
#include "udf_u_list.h"
#undef UUDF
static const struct UncertainEntry uncertain_entries[] = {
#define UUDF(name, id, shape, outs, inputs, help) \
    {#name, shape##_COUNT, outs, call_u_##name, rm_stability_##name##_propagate, plain_u_##name},
#include "udf_u_list.h"
#undef UUDF
};
static const struct UncertainEntry *uncertain_entry(const char *name)
{
    for (size_t i = 0; i < sizeof(uncertain_entries) / sizeof(*uncertain_entries); ++i) {
        if (strcmp(name, uncertain_entries[i].name) == 0) { return &uncertain_entries[i]; }
    }
    return NULL;
}
static int cell_matches(const XLOPER12 *cell, double expected)
{
    if (isnan(expected)) { return cell->xltype == xltypeErr && cell->val.err == xlerrNum; }
    return cell->xltype == xltypeNum && bits(cell->val.num) == bits(expected);
}
/* Run the worksheet function and the core on the same inputs. The first note is returned. */
static int32_t compare_core(HMODULE module, const struct UncertainEntry *entry, const double *v, const double *s,
                            const double *matrix, double *first_sd, double *first_value)
{
    size_t n = entry->inputs;
    XLOPER12 cells_in[64] = {{{0}, 0}};
    XLOPER12 operand = {.val.num = 0, .xltype = xltypeMissing};
    if (matrix != NULL) {
        for (size_t i = 0; i < n * n; ++i) { cells_in[i].xltype = xltypeNum; cells_in[i].val.num = matrix[i]; }
        operand.xltype = xltypeMulti; operand.val.array.lparray = cells_in;
        operand.val.array.rows = (int32_t)n; operand.val.array.columns = (int32_t)n;
    }
    double out_value[2] = {0}; double out_sd[2] = {0}; int32_t out_note[2] = {0};
    double plain[2] = {0};
    int32_t code = entry->core(v, s, matrix, out_value, out_sd, out_note, NULL, NULL);
    const XLOPER12 *actual = entry->call(module, v, s, &operand);
    CHECK(actual != NULL); if (actual == NULL) { return -1; }
    if (code != 0) { CHECK(actual->xltype == xltypeErr); return -1; }
    CHECK(actual->xltype == xltypeMulti && actual->val.array.rows == (int32_t)entry->outputs &&
          actual->val.array.columns == 3 && actual->val.array.lparray != NULL);
    if (actual->xltype != xltypeMulti || actual->val.array.lparray == NULL) { return -1; }
    int32_t plain_code = entry->plain(v, plain);
    for (size_t k = 0; k < entry->outputs; ++k) {
        const XLOPER12 *row = &actual->val.array.lparray[3 * k];
        CHECK(cell_matches(&row[0], out_value[k])); CHECK(cell_matches(&row[1], out_sd[k]));
        CHECK(row[2].xltype == xltypeNum && row[2].val.num == (double)out_note[k]);
        /* The value of an uncertain result has the bits of the plain result. */
        if (out_note[k] != RM_STABILITY_NOTE_UNAVAILABLE) { CHECK(plain_code == 0 && bits(plain[k]) == bits(out_value[k])); }
    }
    *first_sd = out_sd[0]; *first_value = out_value[0];
    return out_note[0];
}
static size_t decimal_list(char *text, double *values, size_t capacity)
{
    char *fields[8];
    size_t count = split_fields(text, ',', fields, 8);
    if (count > capacity) { return capacity + 1; }
    for (size_t i = 0; i < count; ++i) {
        char *end = NULL;
        values[i] = strtod(fields[i], &end);
        if (end == fields[i] || *end != '\0') { return capacity + 1; }
    }
    return count;
}
/* One reference row: the worksheet function agrees with the stored variance within 1e-9. */
static int reference_row(HMODULE module, char *line, double *identity_sd, int *identity_known)
{
    char *fields[8];
    if (split_fields(line, '\t', fields, 8) != 6) { return 0; }
    const struct UncertainEntry *entry = uncertain_entry(fields[0]);
    if (entry == NULL) { return 1; }
    double v[8] = {0}; double s[8] = {0}; double g[8] = {0};
    size_t n = decimal_list(fields[1], v, 8);
    CHECK(n == entry->inputs); CHECK(decimal_list(fields[2], s, 8) == n);
    CHECK(decimal_list(fields[4], g, 8) == n);
    double expected = strtod(fields[5], NULL);
    double matrix[64]; int linked = strcmp(fields[3], "linked") == 0;
    CHECK(linked || strcmp(fields[3], "identity") == 0);
    if (n != entry->inputs) { return 1; }
    for (size_t i = 0; i < n * n; ++i) { matrix[i] = 1.0; if (linked == 0 && i % (n + 1) != 0) { matrix[i] = 0.0; } }
    double sd = 0.0; double value = 0.0; double scale = 0.0;
    for (size_t i = 0; i < n; ++i) { scale += fabs(g[i] * s[i]); }
    int32_t note = compare_core(module, entry, v, s, linked ? matrix : NULL, &sd, &value);
    CHECK(note == 0);
    double tolerance = 1e-9 * (linked ? fmax(fabs(expected), scale) : fabs(expected));
    CHECK(fabs(sd - expected) <= tolerance);
    if (!linked) { *identity_sd = sd; *identity_known = 1; }
    else if (n >= 2 && *identity_known != 0) { CHECK(fabs(sd - *identity_sd) > 1e-9 * (*identity_sd)); }
    *identity_known = linked ? 0 : *identity_known;
    return 1;
}
static void test_uncertain(HMODULE module, const char *fixtures)
{
    (void)fixtures;
    FILE *file = fopen("tests/data/uncertain_reference.tsv", "r");
    CHECK(file != NULL);
    if (file != NULL) {
        char line[4096]; unsigned rows = 0; double identity_sd = 0.0; int known = 0;
        while (fgets(line, (int)sizeof(line), file) != NULL) {
            size_t length = strcspn(line, "\r\n");
            if (length >= sizeof(line)) { CHECK(0); break; }
            line[length] = '\0';
            if (line[0] == '#' || strncmp(line, "function\t", 9) == 0) { continue; }
            CHECK(reference_row(module, line, &identity_sd, &known)); ++rows;
        }
        CHECK(ferror(file) == 0); CHECK(fclose(file) == 0); CHECK(rows > 60);
    }
    double sd = 0.0; double value = 0.0;
    /* Seam: end moment amplification at beta = cos(pi sqrt(p)); johnson at the parabola/Euler seam. */
    const struct UncertainEntry *entry = uncertain_entry("amplification_end_moments");
    const double v2[2] = {0.25, 6.123233995736766e-17}; const double s2[2] = {0.01, 0.01};
    CHECK(entry != NULL);
    if (entry != NULL) { CHECK(compare_core(module, entry, v2, s2, NULL, &sd, &value) == 513); }
    entry = uncertain_entry("johnson_stress");
    const double v3[3] = {250e6, 200e9, 125.66370614359172}; const double s3[3] = {1e6, 1e9, 0.5};
    CHECK(entry != NULL);
    if (entry != NULL) { CHECK(compare_core(module, entry, v3, s3, NULL, &sd, &value) == 769); }
    /* Near a limit and outside it. */
    entry = uncertain_entry("amplification_uniform_load");
    CHECK(entry != NULL);
    if (entry != NULL) {
        const double limits[][3] = {{0.9999, 1e-5, 0}, {0.999999, 1e-4, 257}, {0.5, 0.2, 0}, {0.99, 0.05, 257},
                                    {1.0, 0.1, -1}, {-0.5, 0.1, -1}, {0.5, -1.0, -1}, {0.5, 0.0, 0}};
        for (size_t i = 0; i < sizeof(limits) / sizeof(*limits); ++i) {
            CHECK(compare_core(module, entry, &limits[i][0], &limits[i][1], NULL, &sd, &value) == (int32_t)limits[i][2]);
        }
    }
    /* Second half: a smooth point with a linked matrix and an outside-domain point, against the core. */
    entry = uncertain_entry("rankine_stress");
    CHECK(entry != NULL);
    if (entry != NULL) {
        const double vr[3] = {250e6, 200e9, 100.0}; const double sr[3] = {1e6, 1e9, 1.0};
        const double linked[9] = {1, 0.5, 0.2, 0.5, 1, 0.3, 0.2, 0.3, 1};
        double sd_plain = 0.0; double sd_linked = 0.0;
        CHECK(compare_core(module, entry, vr, sr, NULL, &sd_plain, &value) >= 0);
        CHECK(compare_core(module, entry, vr, sr, linked, &sd_linked, &value) >= 0);
        CHECK(fabs(sd_plain - sd_linked) > 0.0);
        const double vbad[3] = {250e6, 200e9, -1.0};
        CHECK(compare_core(module, entry, vbad, sr, NULL, &sd, &value) == -1);
    }
    /* A wrong-size or non-numeric matrix is #VALUE!; a missing operand means no correlation. */
    entry = uncertain_entry("euler_stress");
    CHECK(entry != NULL);
    if (entry != NULL) {
        double v[2] = {200000.0, 100.0}; double s[2] = {10.0, 1.0};
        XLOPER12 bad = {.val.num = 1, .xltype = xltypeNum};
        const XLOPER12 *answer = entry->call(module, v, s, &bad);
        CHECK(answer != NULL && answer->xltype == xltypeErr && answer->val.err == xlerrValue);
        answer = entry->call(module, v, s, NULL);
        CHECK(answer != NULL && answer->xltype == xltypeMulti);
        double s_bad[2] = {-1.0, 1.0};
        answer = entry->call(module, v, s_bad, NULL);
        CHECK(answer != NULL && answer->xltype == xltypeErr && answer->val.err == xlerrNum);
        const double not_psd[4] = {1.0, 2.0, 2.0, 1.0};
        CHECK(compare_core(module, entry, v, s, not_psd, &sd, &value) == -1);
    }
}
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
    CHECK(registrations == 61);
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
    printf("XLL: %u registrations, 61 UDFs, %u failures\n", registrations, failures);
    return failures == 0 ? 0 : 1;
}
