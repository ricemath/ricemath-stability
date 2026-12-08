/* Included by the host harness: check the guide against exported UDF results. */
#ifndef XLL_TEST_FILE
/* Compiled alone (lint): declare what the harness supplies, so the file is self-contained. */
#include <stdio.h>
#include <stddef.h>
#include <string.h>
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include "xll_abi.h"
static unsigned docs_failures;
static const char *const names[] = {
#define UDF(name, id, shape, inputs, help) "STABILITY." #id,
#include "udf_list.h"
#undef UDF
};
#define CHECK(call) do { if ((call) == 0) { ++docs_failures; } } while (0)
#endif
static int docs_line(FILE *file, char *line, size_t capacity)
{
    if (fgets(line, (int)capacity, file) == NULL) { return 0; }
    size_t length = strcspn(line, "\r\n");
    if (length >= capacity - 1) { return 0; }
    line[length] = '\0';
    return 1;
}
static int docs_expect(FILE *file, const char *expected, unsigned number)
{
    char line[2048];
    int read = docs_line(file, line, sizeof(line));
    if (read != 0 && strcmp(line, expected) == 0) { return 1; }
    fprintf(stderr, "XLL document example line %u: expected [%s], found [%s]\n",
            number, expected, read != 0 ? line : "end of file or overlong line");
    return 0;
}
static int docs_examples(HMODULE module, char output[4][256])
{
    typedef XLOPER12 *(*EulerFunction)(double, double, double);
    typedef XLOPER12 *(*AlignmentFunction)(double, double);
    typedef XLOPER12 *(*BeamFunction)(double);
    EulerFunction euler = NULL;
    AlignmentFunction alignment = NULL;
    BeamFunction beam = NULL;
    FARPROC address = GetProcAddress(module, "xll_euler_load");
    _Static_assert(sizeof(euler) == sizeof(address), "function pointer ABI");
    _Static_assert(sizeof(alignment) == sizeof(address), "function pointer ABI");
    _Static_assert(sizeof(beam) == sizeof(address), "function pointer ABI");
    memcpy((void *)&euler, (const void *)&address, sizeof(euler));
    address = GetProcAddress(module, "xll_k_sway");
    memcpy((void *)&alignment, (const void *)&address, sizeof(alignment));
    address = GetProcAddress(module, "xll_amplification_uniform_load");
    memcpy((void *)&beam, (const void *)&address, sizeof(beam));
    if (euler == NULL || alignment == NULL || beam == NULL) { return 0; }
    const XLOPER12 *value = euler(200000, 1e6, 3000);
    if (value == NULL || value->xltype != xltypeNum) { return 0; }
    (void)snprintf(output[0], 256, "STABILITY.EULER_LOAD(200000,1000000,3000): %.12g", value->val.num);
    value = alignment(1, 1);
    if (value == NULL || value->xltype != xltypeNum) { return 0; }
    (void)snprintf(output[1], 256, "STABILITY.K_SWAY(1,1): %.12g", value->val.num);
    value = beam(0.5);
    if (value == NULL || value->xltype != xltypeNum) { return 0; }
    (void)snprintf(output[2], 256, "STABILITY.AMPLIFICATION_UNIFORM_LOAD(0.5): %.12g", value->val.num);
    value = euler(-1, 1e6, 3000);
    if (value == NULL || value->xltype != xltypeErr || value->val.err != xlerrNum) { return 0; }
    (void)snprintf(output[3], 256, "STABILITY.EULER_LOAD(-1,1000000,3000): #NUM!");
    return 1;
}
static int docs_block(FILE *file, char output[4][256])
{
    if (docs_expect(file, "```text", 0) == 0) { return 0; }
    for (unsigned i = 0; i < 4; ++i) {
        if (docs_expect(file, output[i], i + 1) == 0) { return 0; }
    }
    return docs_expect(file, "```", 5);
}
static void test_docs(HMODULE module)
{
    char output[4][256];
    int valid = docs_examples(module, output);
    CHECK(valid);
    if (valid == 0) { return; }
    for (size_t i = 0; i < 4; ++i) { puts(output[i]); }
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { fprintf(stderr, "XLL document missing: docs/excel-xll.md\n"); CHECK(0); return; }
    unsigned documented[sizeof(names) / sizeof(*names)] = {0};
    char line[2048];
    int marker = 0;
    while (docs_line(file, line, sizeof(line)) != 0) {
        for (size_t i = 0; i < sizeof(names) / sizeof(*names); ++i) {
            char prefix[256];
            (void)snprintf(prefix, sizeof(prefix), "| `%s` |", names[i]);
            if (strncmp(line, prefix, strlen(prefix)) == 0) { ++documented[i]; }
        }
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            ++marker;
            int equal = docs_block(file, output);
            CHECK(equal);
            if (equal == 0) { break; }
        }
    }
    CHECK(ferror(file) == 0); CHECK(fclose(file) == 0); CHECK(marker == 1);
    for (size_t i = 0; i < sizeof(names) / sizeof(*names); ++i) {
        if (documented[i] != 1) {
            fprintf(stderr, "XLL document: expected one function row for %s, found %u\n", names[i], documented[i]);
            CHECK(0);
        }
    }
}
#ifndef XLL_TEST_FILE
unsigned docs_run(HMODULE module);
/* Entry point for the lone compile: run the check and return the failure count. */
unsigned docs_run(HMODULE module)
{
    test_docs(module);
    return docs_failures;
}
#endif
