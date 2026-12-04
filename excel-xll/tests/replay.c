/* Included by the host harness: replay native f64 results through exported UDFs. */
#include <errno.h>
#include <stdlib.h>

#define S1_VALUES args[0]
#define S2_VALUES S1_VALUES, args[1]
#define S3_VALUES S2_VALUES, args[2]
#define S4_VALUES S3_VALUES, args[3]
#define S5_VALUES S4_VALUES, args[4]
#define S6_VALUES S5_VALUES, args[5]
#define S8_VALUES S6_VALUES, args[6], args[7]
#define P1_VALUES S1_VALUES
#define P2_VALUES S2_VALUES
#define S1_COUNT 1
#define S2_COUNT 2
#define S3_COUNT 3
#define S4_COUNT 4
#define S5_COUNT 5
#define S6_COUNT 6
#define S8_COUNT 8
#define P1_COUNT S1_COUNT
#define P2_COUNT S2_COUNT
#define SCALAR_OUT &native[0], NULL
#define S1_OUT SCALAR_OUT
#define S2_OUT SCALAR_OUT
#define S3_OUT SCALAR_OUT
#define S4_OUT SCALAR_OUT
#define S5_OUT SCALAR_OUT
#define S6_OUT SCALAR_OUT
#define S8_OUT SCALAR_OUT
#define P1_OUT &native[0], &native[1], NULL
#define P2_OUT P1_OUT
#define UDF(name, id, shape, inputs, help) \
static XLOPER12 *replay_##name(HMODULE module, const double *args, double *native, int32_t *status) { \
    typedef XLOPER12 *(*Function)(shape##_ARGS); Function function = NULL; \
    FARPROC address = GetProcAddress(module, "xll_" #name); \
    _Static_assert(sizeof(function) == sizeof(address), "function pointer ABI"); \
    memcpy((void *)&function, (const void *)&address, sizeof(function)); \
    *status = rm_stability_##name(shape##_VALUES, shape##_OUT); \
    return function == NULL ? NULL : function(shape##_VALUES); }
#include "udf_list.h"
#undef UDF
struct ReplayEntry { const char *name; size_t argument_count; XLOPER12 *(*call)(HMODULE, const double *, double *, int32_t *); };
static const struct ReplayEntry replay_entries[] = {
#define UDF(name, id, shape, inputs, help) {#name, shape##_COUNT, replay_##name},
#include "udf_list.h"
#undef UDF
};
/* Function numbers belong to the shared R format, independently of registration. */
static const char *const replay_names[] = {
    "euler_load", "stepped_column_factor", "euler_load_foundation", "euler_stress",
    "euler_slenderness", "secant_max_stress", "secant_yield_stress",
    "secant_max_stress_unequal", "secant_yield_stress_unequal", "k_braced", "k_sway",
    "g_for_k_braced", "g_for_k_sway", "stability_functions", "amplification_uniform_load",
    "amplification_point_load", "amplification_end_moments", "amplification_fixed_uniform_end",
    "amplification_fixed_uniform_mid", "amplification_fixed_point_load",
    "deflection_amplification_uniform_load", "deflection_amplification_point_load",
    "deflection_amplification_fixed_uniform_load", "deflection_amplification_fixed_point_load",
    "johnson_transition", "johnson_stress", "rankine_stress", "tangent_modulus",
    "tangent_modulus_stress", "ltb_moment", "ltb_length", "ltb_moment_monosymmetric",
    "plate_k_compression", "plate_k_biaxial", "plate_critical_stress",
    "plate_k_compression_clamped", "plate_k_compression_free_edge", "torsional_load",
    "flexural_torsional_symmetric", "flexural_torsional_load"
};
static const unsigned required_ids[] = {0, 3, 4, 5, 6, 9, 10, 14, 15, 16, 24, 25, 26, 29, 30, 32, 33, 34, 37, 38, 39};
static const struct ReplayEntry *replay_entry(const char *name)
{
    for (size_t i = 0; i < sizeof(replay_entries) / sizeof(*replay_entries); ++i) {
        if (strcmp(name, replay_entries[i].name) == 0) { return &replay_entries[i]; }
    }
    return NULL;
}
static size_t split_fields(char *text, char delimiter, char **fields, size_t capacity)
{
    size_t count = 0;
    for (;;) {
        if (count == capacity) { return capacity + 1; }
        fields[count++] = text;
        char *next = strchr(text, delimiter);
        if (next == NULL) { return count; }
        *next = '\0'; text = next + 1;
    }
}
static int unsigned_field(const char *text, unsigned long *value)
{
    char *end = NULL;
    errno = 0; *value = strtoul(text, &end, 10);
    return errno == 0 && end != text && *end == '\0' && *text != '-';
}
static size_t decode_values(char *text, double *values, size_t capacity)
{
    if (strcmp(text, "-") == 0) { return 0; }
    char *fields[8];
    size_t count = split_fields(text, ',', fields, capacity);
    if (count > capacity) { return capacity + 1; }
    for (size_t i = 0; i < count; ++i) {
        char *end = NULL;
        if (strlen(fields[i]) != 16 || strspn(fields[i], "0123456789abcdef") != 16) { return capacity + 1; }
        errno = 0;
        uint64_t representation = strtoull(fields[i], &end, 16);
        if (errno != 0 || *end != '\0') { return capacity + 1; }
        memcpy(&values[i], &representation, sizeof(representation));
    }
    return count;
}
static int replay_equal(const XLOPER12 *actual, const double *expected, const double *native,
                        size_t count, unsigned long status, int32_t native_status)
{
    if (actual == NULL || status != (unsigned long)native_status) { return 0; }
    if (status != 0) {
        unsigned long kind = status & 255UL;
        int error = kind == RM_STABILITY_INVALID_INPUT || kind == RM_STABILITY_NOT_FINITE ? xlerrNum : xlerrValue;
        return count == 0 && actual->xltype == xltypeErr && actual->val.err == error;
    }
    if (count == 2) {
        if (actual->xltype != xltypeMulti || actual->val.array.rows != 1 ||
            actual->val.array.columns != 2 || actual->val.array.lparray == NULL) { return 0; }
        actual = actual->val.array.lparray;
    } else if (count != 1) { return 0; }
    for (size_t i = 0; i < count; ++i) {
        if (actual[i].xltype != xltypeNum || bits(actual[i].val.num) != bits(expected[i]) ||
            bits(native[i]) != bits(expected[i])) { return 0; }
    }
    return 1;
}
struct ReplayCounts { unsigned long lines; unsigned long replayed; unsigned long skipped; unsigned long differences; unsigned long good[40]; unsigned long omitted[40]; };
static int replay_row(HMODULE module, char *line, struct ReplayCounts *counts)
{
    char *fields[8]; unsigned long id = 0; unsigned long status = 0;
    if (split_fields(line, '\t', fields, 8) != 8 || strcmp(fields[0], "R") != 0 ||
        !unsigned_field(fields[2], &id) || id >= 40 || !unsigned_field(fields[6], &status)) { return 0; }
    ++counts->lines;
    if (strcmp(fields[1], "f32") == 0) { ++counts->skipped; return 1; }
    if (strcmp(fields[1], "f64") != 0) { return 0; }
    const struct ReplayEntry *entry = replay_entry(replay_names[id]);
    if (entry == NULL) { ++counts->skipped; ++counts->omitted[id]; return 1; }
    double args[8] = {0}; double expected[2] = {0}; double native[2] = {0}; int32_t native_status = 0;
    if (decode_values(fields[4], args, 8) != entry->argument_count) { return 0; }
    size_t count = decode_values(fields[5], expected, 2);
    const XLOPER12 *actual = entry->call(module, args, native, &native_status);
    ++counts->replayed;
    if (!replay_equal(actual, expected, native, count, status, native_status)) {
        if (counts->differences < 10) { fprintf(stderr, "XLL difference: %s %s status %lu\n", entry->name, fields[3], status); }
        ++counts->differences;
    } else if (status == 0) { ++counts->good[id]; }
    return 1;
}
static void replay_file(HMODULE module, const char *path)
{
    FILE *file = path == NULL ? NULL : fopen(path, "r");
    CHECK(file != NULL);
    if (file == NULL) { return; }
    struct ReplayCounts counts = {0}; char line[16384]; int ended = 0;
    while (fgets(line, sizeof(line), file) != NULL) {
        size_t length = strcspn(line, "\r\n");
        if (length >= sizeof(line) - 1) { CHECK(0); break; }
        line[length] = '\0';
        if (ended != 0) { CHECK(0); break; }
        if (strncmp(line, "END ", 4) == 0) {
            unsigned long total = 0;
            CHECK(unsigned_field(line + 4, &total) && total == counts.lines); ended = 1;
        } else if (!replay_row(module, line, &counts)) { CHECK(0); break; }
    }
    CHECK(ferror(file) == 0); CHECK(fclose(file) == 0); CHECK(ended == 1);
    for (size_t i = 0; i < sizeof(required_ids) / sizeof(*required_ids); ++i) {
        unsigned id = required_ids[i];
        if (replay_entry(replay_names[id]) == NULL || counts.good[id] == 0) {
            fprintf(stderr, "missing UDF row or successful replay: rm_stability_%s\n", replay_names[id]); CHECK(0);
        }
    }
    for (size_t i = 0; i < 40; ++i) {
        if (counts.omitted[i] != 0) { printf("XLL unregistered: %s: %lu rows\n", replay_names[i], counts.omitted[i]); }
    }
    CHECK(counts.differences == 0);
    printf("XLL replay: %lu lines, %lu replayed, %lu skipped, %lu differences\n",
           counts.lines, counts.replayed, counts.skipped, counts.differences);
}
