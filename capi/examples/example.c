/* Build and link commands: docs/c-api.md. */
#include "ricemath_stability.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double out = 0;
    double m = 0;
    float out_f32 = 0;
    rm_stability_error_detail detail;
    int32_t code;

    if (rm_stability_euler_load(200000, 1e6, 3000, &out, NULL) != 0) { return 1; }
    (void)printf("euler_load: %.15g\n", out);
    if (rm_stability_secant_yield_stress(250, 200000, 100, 0.25, &out, NULL) != 0) { return 1; }
    (void)printf("secant_yield_stress: %.15g\n", out);
    if (rm_stability_plate_k_compression(1.5, &out, &m, NULL) != 0) { return 1; }
    (void)printf("plate_k_compression: k=%.15g m=%.15g\n", out, m);
    if (rm_stability_k_sway(1, 1, &out, NULL) != 0) { return 1; }
    (void)printf("k_sway: %.15g\n", out);
    if (rm_stability_ltb_moment(2e5, 8e4, 1e6, 1e4, 1e10, 3000, 1, 1, &out, NULL) != 0) { return 1; }
    (void)printf("ltb_moment: %.15g\n", out);
    if (rm_stability_euler_load_f32(200000, 1e6f, 3000, &out_f32, NULL) != 0) { return 1; }
    (void)printf("euler_load_f32: %.6g\n", (double)out_f32);
    code = rm_stability_euler_load(-1, 1e6, 3000, &out, &detail);
    (void)printf("error: code=%" PRId32 " kind=%" PRId32 " name=%s position=%" PRId32 " field=%s\n",
                 code, rm_stability_error_kind(code), rm_stability_error_kind_name(code),
                 code / 256 - 1, detail.field);
    return 0;
}
