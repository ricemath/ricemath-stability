/* Optional uncertainty interface. The plain header is unchanged and is included here.
 *
 * Measured types: each has its own guard, so a second header of another library
 * may define the same type with the same layout. Each guard name is also defined
 * inside its guard.
 *
 * Note encoding (outputs only): 0 is nothing to report; otherwise
 * kind + 256 * (input position + 1), where input position is zero-based.
 * Kind 1 is near_limit. Kind 2 is unavailable (value and std_dev are NaN).
 * A kind alone is a seam with no named input. A call with a note returns status 0.
 * rm_stability_note_text returns static text that must not be freed.
 */
#ifndef RICEMATH_STABILITY_UNCERTAIN_H
#define RICEMATH_STABILITY_UNCERTAIN_H
#include <stdint.h>
#include "ricemath_stability.h"
#ifdef __cplusplus
extern "C" {
#endif

#define RM_STABILITY_NOTE_NONE 0
#define RM_STABILITY_NOTE_NEAR_LIMIT 1
#define RM_STABILITY_NOTE_UNAVAILABLE 2

#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif

/* Static text for a note. */
const char *rm_stability_note_text(int32_t note);

#ifdef __cplusplus
}
#endif
#endif
