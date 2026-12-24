/* Both headers, other library first, then ours; a value is shared. */
#include "coexist.h"
#include "ricemath_stability_uncertain.h"

int main(void) {
    rm_measured_out m = {1.0, 0.5, 257};
    rm_measured_out_f32 f = {1.0F, 0.5F, 0};
    return (m.note == 257 && f.note == 0) ? 0 : 1;
}
