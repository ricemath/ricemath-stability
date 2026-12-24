/* Both headers, ours first, then the other library. */
#include "ricemath_stability_uncertain.h"
#include "coexist.h"

int main(void) {
    rm_measured m = {1.0, 0.5};
    rm_measured_f32 f = {1.0F, 0.5F};
    return (m.std_dev > 0.4 && f.std_dev > 0.4F) ? 0 : 1;
}
