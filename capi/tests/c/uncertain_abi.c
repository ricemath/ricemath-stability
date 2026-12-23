/* C99 ABI check of the optional uncertainty header: sizes and offsets. */
#include <stddef.h>
#include <stdio.h>
#include "ricemath_stability_uncertain.h"

#define CHECK(c) do { if (!(c)) { (void)printf("fail: %s\n", #c); return 1; } } while (0)

int main(void) {
    CHECK(sizeof(rm_measured) == 16 && offsetof(rm_measured, value) == 0 && offsetof(rm_measured, std_dev) == 8);
    CHECK(sizeof(rm_measured_out) == 24 && offsetof(rm_measured_out, std_dev) == 8 && offsetof(rm_measured_out, note) == 16);
    CHECK(sizeof(rm_measured_f32) == 8 && offsetof(rm_measured_f32, std_dev) == 4);
    CHECK(sizeof(rm_measured_out_f32) == 12 && offsetof(rm_measured_out_f32, std_dev) == 4 && offsetof(rm_measured_out_f32, note) == 8);
    return 0;
}
