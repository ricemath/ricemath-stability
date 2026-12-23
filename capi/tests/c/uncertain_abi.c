/* C99 ABI check of the optional uncertainty header: sizes, offsets and note text. */
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_stability_uncertain.h"

#define CHECK(c) do { if (!(c)) { (void)printf("fail: %s\n", #c); return 1; } } while (0)

int main(void) {
    CHECK(sizeof(rm_measured) == 16 && offsetof(rm_measured, value) == 0 && offsetof(rm_measured, std_dev) == 8);
    CHECK(sizeof(rm_measured_out) == 24 && offsetof(rm_measured_out, std_dev) == 8 && offsetof(rm_measured_out, note) == 16);
    CHECK(sizeof(rm_measured_f32) == 8 && offsetof(rm_measured_f32, std_dev) == 4);
    CHECK(sizeof(rm_measured_out_f32) == 12 && offsetof(rm_measured_out_f32, std_dev) == 4 && offsetof(rm_measured_out_f32, note) == 8);
    CHECK(strcmp(rm_stability_note_text(0), "no report") == 0);
    CHECK(strcmp(rm_stability_note_text(1), "near_limit") == 0);
    CHECK(strcmp(rm_stability_note_text(2), "unavailable") == 0);
    CHECK(strcmp(rm_stability_note_text(1 + 256 * 2), "near_limit at a named input") == 0);
    CHECK(strcmp(rm_stability_note_text(2 + 256), "unavailable at a named input") == 0);
    CHECK(strcmp(rm_stability_note_text(99), "unknown note") == 0);
    return 0;
}
