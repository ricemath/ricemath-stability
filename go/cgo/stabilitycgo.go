//go:build cgo

package stabilitycgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_stability_capi.a -ldl -lpthread -lm
#include "ricemath_stability.h"
*/
import "C"

import (
	"fmt"
	"strings"

	stability "github.com/ricemath/ricemath-stability-rust/go"
)

type (
	detail = C.rm_stability_error_detail
	floats interface{ ~float32 | ~float64 }
	d64    = C.double
	d32    = C.float
	status = C.int32_t
)

// fail maps a status code and its error record to the error of package stability.
// names holds the C argument names; the position in the code selects one.
func fail(code status, d *detail, names string) error {
	kind, pos := int(code&255), int(code>>8)-1
	switch kind {
	case C.RM_STABILITY_INVALID_INPUT:
		name := C.GoString(&d.field[0])
		if all := strings.Fields(names); pos >= 0 && pos < len(all) {
			name = all[pos]
		}
		return &stability.InvalidInputError{Name: name, Reason: C.GoString(&d.reason[0])}
	case C.RM_STABILITY_NOT_FINITE:
		return &stability.NotFiniteError{}
	case C.RM_STABILITY_NOT_CONVERGED:
		return &stability.NotConvergedError{Steps: uint32(d.found)}
	}
	return fmt.Errorf("stabilitycgo: %s (status %d)", C.GoString(C.rm_stability_error_kind_name(code)), code)
}

// one runs a C function with a scalar result and its own error record.
func one[T, O floats](names string, f func(*O, *detail) status) (T, error) {
	var out O
	var d detail
	if code := f(&out, &d); code != 0 {
		return 0, fail(code, &d, names)
	}
	return T(out), nil
}

// two runs a C function with a pair of results and its own error record.
func two[T, O floats](names string, f func(*O, *O, *detail) status) ([2]T, error) {
	var out [2]O
	var d detail
	if code := f(&out[0], &out[1], &d); code != 0 {
		return [2]T{}, fail(code, &d, names)
	}
	return [2]T{T(out[0]), T(out[1])}, nil
}

// EulerLoad calls rm_stability_euler_load.
func EulerLoad(e, i, lEff float64) (float64, error) {
	return one[float64]("e i l_eff", func(o *d64, d *detail) status {
		return C.rm_stability_euler_load(d64(e), d64(i), d64(lEff), o, d)
	})
}

// EulerLoadF32 calls rm_stability_euler_load_f32.
func EulerLoadF32(e, i, lEff float32) (float32, error) {
	return one[float32]("e i l_eff", func(o *d32, d *detail) status {
		return C.rm_stability_euler_load_f32(d32(e), d32(i), d32(lEff), o, d)
	})
}

// EulerStress calls rm_stability_euler_stress.
func EulerStress(e, slenderness float64) (float64, error) {
	return one[float64]("e slenderness", func(o *d64, d *detail) status {
		return C.rm_stability_euler_stress(d64(e), d64(slenderness), o, d)
	})
}

// EulerStressF32 calls rm_stability_euler_stress_f32.
func EulerStressF32(e, slenderness float32) (float32, error) {
	return one[float32]("e slenderness", func(o *d32, d *detail) status {
		return C.rm_stability_euler_stress_f32(d32(e), d32(slenderness), o, d)
	})
}

// EulerSlenderness calls rm_stability_euler_slenderness.
func EulerSlenderness(e, stress float64) (float64, error) {
	return one[float64]("e stress", func(o *d64, d *detail) status {
		return C.rm_stability_euler_slenderness(d64(e), d64(stress), o, d)
	})
}

// EulerSlendernessF32 calls rm_stability_euler_slenderness_f32.
func EulerSlendernessF32(e, stress float32) (float32, error) {
	return one[float32]("e stress", func(o *d32, d *detail) status {
		return C.rm_stability_euler_slenderness_f32(d32(e), d32(stress), o, d)
	})
}

// SecantMaxStress calls rm_stability_secant_max_stress.
func SecantMaxStress(sigma, e, slenderness, ecc float64) (float64, error) {
	return one[float64]("sigma e slenderness ecc", func(o *d64, d *detail) status {
		return C.rm_stability_secant_max_stress(d64(sigma), d64(e), d64(slenderness), d64(ecc), o, d)
	})
}

// SecantMaxStressF32 calls rm_stability_secant_max_stress_f32.
func SecantMaxStressF32(sigma, e, slenderness, ecc float32) (float32, error) {
	return one[float32]("sigma e slenderness ecc", func(o *d32, d *detail) status {
		return C.rm_stability_secant_max_stress_f32(d32(sigma), d32(e), d32(slenderness), d32(ecc), o, d)
	})
}

// SecantYieldStress calls rm_stability_secant_yield_stress.
func SecantYieldStress(yieldStress, e, slenderness, ecc float64) (float64, error) {
	return one[float64]("yield_stress e slenderness ecc", func(o *d64, d *detail) status {
		return C.rm_stability_secant_yield_stress(d64(yieldStress), d64(e), d64(slenderness), d64(ecc), o, d)
	})
}

// SecantYieldStressF32 calls rm_stability_secant_yield_stress_f32.
func SecantYieldStressF32(yieldStress, e, slenderness, ecc float32) (float32, error) {
	return one[float32]("yield_stress e slenderness ecc", func(o *d32, d *detail) status {
		return C.rm_stability_secant_yield_stress_f32(d32(yieldStress), d32(e), d32(slenderness), d32(ecc), o, d)
	})
}

// JohnsonTransition calls rm_stability_johnson_transition.
func JohnsonTransition(yieldStress, e float64) (float64, error) {
	return one[float64]("yield_stress e", func(o *d64, d *detail) status {
		return C.rm_stability_johnson_transition(d64(yieldStress), d64(e), o, d)
	})
}

// JohnsonTransitionF32 calls rm_stability_johnson_transition_f32.
func JohnsonTransitionF32(yieldStress, e float32) (float32, error) {
	return one[float32]("yield_stress e", func(o *d32, d *detail) status {
		return C.rm_stability_johnson_transition_f32(d32(yieldStress), d32(e), o, d)
	})
}

// JohnsonStress calls rm_stability_johnson_stress.
func JohnsonStress(yieldStress, e, slenderness float64) (float64, error) {
	return one[float64]("yield_stress e slenderness", func(o *d64, d *detail) status {
		return C.rm_stability_johnson_stress(d64(yieldStress), d64(e), d64(slenderness), o, d)
	})
}

// JohnsonStressF32 calls rm_stability_johnson_stress_f32.
func JohnsonStressF32(yieldStress, e, slenderness float32) (float32, error) {
	return one[float32]("yield_stress e slenderness", func(o *d32, d *detail) status {
		return C.rm_stability_johnson_stress_f32(d32(yieldStress), d32(e), d32(slenderness), o, d)
	})
}

// RankineStress calls rm_stability_rankine_stress.
func RankineStress(yieldStress, e, slenderness float64) (float64, error) {
	return one[float64]("yield_stress e slenderness", func(o *d64, d *detail) status {
		return C.rm_stability_rankine_stress(d64(yieldStress), d64(e), d64(slenderness), o, d)
	})
}

// RankineStressF32 calls rm_stability_rankine_stress_f32.
func RankineStressF32(yieldStress, e, slenderness float32) (float32, error) {
	return one[float32]("yield_stress e slenderness", func(o *d32, d *detail) status {
		return C.rm_stability_rankine_stress_f32(d32(yieldStress), d32(e), d32(slenderness), o, d)
	})
}

// KBraced calls rm_stability_k_braced.
func KBraced(ga, gb float64) (float64, error) {
	return one[float64]("ga gb", func(o *d64, d *detail) status {
		return C.rm_stability_k_braced(d64(ga), d64(gb), o, d)
	})
}

// KBracedF32 calls rm_stability_k_braced_f32.
func KBracedF32(ga, gb float32) (float32, error) {
	return one[float32]("ga gb", func(o *d32, d *detail) status {
		return C.rm_stability_k_braced_f32(d32(ga), d32(gb), o, d)
	})
}

// KSway calls rm_stability_k_sway.
func KSway(ga, gb float64) (float64, error) {
	return one[float64]("ga gb", func(o *d64, d *detail) status {
		return C.rm_stability_k_sway(d64(ga), d64(gb), o, d)
	})
}

// KSwayF32 calls rm_stability_k_sway_f32.
func KSwayF32(ga, gb float32) (float32, error) {
	return one[float32]("ga gb", func(o *d32, d *detail) status {
		return C.rm_stability_k_sway_f32(d32(ga), d32(gb), o, d)
	})
}

// TorsionalLoad calls rm_stability_torsional_load.
func TorsionalLoad(e, g, j, cw, lz, r0 float64) (float64, error) {
	return one[float64]("e g j cw l_z r0", func(o *d64, d *detail) status {
		return C.rm_stability_torsional_load(d64(e), d64(g), d64(j), d64(cw), d64(lz), d64(r0), o, d)
	})
}

// TorsionalLoadF32 calls rm_stability_torsional_load_f32.
func TorsionalLoadF32(e, g, j, cw, lz, r0 float32) (float32, error) {
	return one[float32]("e g j cw l_z r0", func(o *d32, d *detail) status {
		return C.rm_stability_torsional_load_f32(d32(e), d32(g), d32(j), d32(cw), d32(lz), d32(r0), o, d)
	})
}

// FlexuralTorsionalSymmetric calls rm_stability_flexural_torsional_symmetric.
func FlexuralTorsionalSymmetric(py, pz, h float64) (float64, error) {
	return one[float64]("py pz h", func(o *d64, d *detail) status {
		return C.rm_stability_flexural_torsional_symmetric(d64(py), d64(pz), d64(h), o, d)
	})
}

// FlexuralTorsionalSymmetricF32 calls rm_stability_flexural_torsional_symmetric_f32.
func FlexuralTorsionalSymmetricF32(py, pz, h float32) (float32, error) {
	return one[float32]("py pz h", func(o *d32, d *detail) status {
		return C.rm_stability_flexural_torsional_symmetric_f32(d32(py), d32(pz), d32(h), o, d)
	})
}

// FlexuralTorsionalLoad calls rm_stability_flexural_torsional_load.
func FlexuralTorsionalLoad(px, py, pz, x0, y0, r0 float64) (float64, error) {
	return one[float64]("px py pz x0 y0 r0", func(o *d64, d *detail) status {
		return C.rm_stability_flexural_torsional_load(d64(px), d64(py), d64(pz), d64(x0), d64(y0), d64(r0), o, d)
	})
}

// FlexuralTorsionalLoadF32 calls rm_stability_flexural_torsional_load_f32.
func FlexuralTorsionalLoadF32(px, py, pz, x0, y0, r0 float32) (float32, error) {
	return one[float32]("px py pz x0 y0 r0", func(o *d32, d *detail) status {
		return C.rm_stability_flexural_torsional_load_f32(d32(px), d32(py), d32(pz), d32(x0), d32(y0), d32(r0), o, d)
	})
}

// LtbMoment calls rm_stability_ltb_moment.
func LtbMoment(e, g, iy, j, cw, l, k, kw float64) (float64, error) {
	return one[float64]("e g iy j cw l k kw", func(o *d64, d *detail) status {
		return C.rm_stability_ltb_moment(d64(e), d64(g), d64(iy), d64(j), d64(cw), d64(l), d64(k), d64(kw), o, d)
	})
}

// LtbMomentF32 calls rm_stability_ltb_moment_f32.
func LtbMomentF32(e, g, iy, j, cw, l, k, kw float32) (float32, error) {
	return one[float32]("e g iy j cw l k kw", func(o *d32, d *detail) status {
		return C.rm_stability_ltb_moment_f32(d32(e), d32(g), d32(iy), d32(j), d32(cw), d32(l), d32(k), d32(kw), o, d)
	})
}

// LtbLength calls rm_stability_ltb_length.
func LtbLength(e, g, iy, j, cw, m float64) (float64, error) {
	return one[float64]("e g iy j cw m", func(o *d64, d *detail) status {
		return C.rm_stability_ltb_length(d64(e), d64(g), d64(iy), d64(j), d64(cw), d64(m), o, d)
	})
}

// LtbLengthF32 calls rm_stability_ltb_length_f32.
func LtbLengthF32(e, g, iy, j, cw, m float32) (float32, error) {
	return one[float32]("e g iy j cw m", func(o *d32, d *detail) status {
		return C.rm_stability_ltb_length_f32(d32(e), d32(g), d32(iy), d32(j), d32(cw), d32(m), o, d)
	})
}

// PlateKCompression calls rm_stability_plate_k_compression.
func PlateKCompression(alpha float64) ([2]float64, error) {
	return two[float64]("alpha", func(k, m *d64, d *detail) status {
		return C.rm_stability_plate_k_compression(d64(alpha), k, m, d)
	})
}

// PlateKCompressionF32 calls rm_stability_plate_k_compression_f32.
func PlateKCompressionF32(alpha float32) ([2]float32, error) {
	return two[float32]("alpha", func(k, m *d32, d *detail) status {
		return C.rm_stability_plate_k_compression_f32(d32(alpha), k, m, d)
	})
}

// PlateKBiaxial calls rm_stability_plate_k_biaxial.
func PlateKBiaxial(alpha, phi float64) ([2]float64, error) {
	return two[float64]("alpha phi", func(k, m *d64, d *detail) status {
		return C.rm_stability_plate_k_biaxial(d64(alpha), d64(phi), k, m, d)
	})
}

// PlateKBiaxialF32 calls rm_stability_plate_k_biaxial_f32.
func PlateKBiaxialF32(alpha, phi float32) ([2]float32, error) {
	return two[float32]("alpha phi", func(k, m *d32, d *detail) status {
		return C.rm_stability_plate_k_biaxial_f32(d32(alpha), d32(phi), k, m, d)
	})
}

// PlateCriticalStress calls rm_stability_plate_critical_stress.
func PlateCriticalStress(k, e, nu, t, b float64) (float64, error) {
	return one[float64]("k e nu t b", func(o *d64, d *detail) status {
		return C.rm_stability_plate_critical_stress(d64(k), d64(e), d64(nu), d64(t), d64(b), o, d)
	})
}

// PlateCriticalStressF32 calls rm_stability_plate_critical_stress_f32.
func PlateCriticalStressF32(k, e, nu, t, b float32) (float32, error) {
	return one[float32]("k e nu t b", func(o *d32, d *detail) status {
		return C.rm_stability_plate_critical_stress_f32(d32(k), d32(e), d32(nu), d32(t), d32(b), o, d)
	})
}

// AmplificationUniformLoad calls rm_stability_amplification_uniform_load.
func AmplificationUniformLoad(p float64) (float64, error) {
	return one[float64]("p", func(o *d64, d *detail) status {
		return C.rm_stability_amplification_uniform_load(d64(p), o, d)
	})
}

// AmplificationUniformLoadF32 calls rm_stability_amplification_uniform_load_f32.
func AmplificationUniformLoadF32(p float32) (float32, error) {
	return one[float32]("p", func(o *d32, d *detail) status {
		return C.rm_stability_amplification_uniform_load_f32(d32(p), o, d)
	})
}

// AmplificationPointLoad calls rm_stability_amplification_point_load.
func AmplificationPointLoad(p float64) (float64, error) {
	return one[float64]("p", func(o *d64, d *detail) status {
		return C.rm_stability_amplification_point_load(d64(p), o, d)
	})
}

// AmplificationPointLoadF32 calls rm_stability_amplification_point_load_f32.
func AmplificationPointLoadF32(p float32) (float32, error) {
	return one[float32]("p", func(o *d32, d *detail) status {
		return C.rm_stability_amplification_point_load_f32(d32(p), o, d)
	})
}

// AmplificationEndMoments calls rm_stability_amplification_end_moments.
func AmplificationEndMoments(p, beta float64) (float64, error) {
	return one[float64]("p beta", func(o *d64, d *detail) status {
		return C.rm_stability_amplification_end_moments(d64(p), d64(beta), o, d)
	})
}

// AmplificationEndMomentsF32 calls rm_stability_amplification_end_moments_f32.
func AmplificationEndMomentsF32(p, beta float32) (float32, error) {
	return one[float32]("p beta", func(o *d32, d *detail) status {
		return C.rm_stability_amplification_end_moments_f32(d32(p), d32(beta), o, d)
	})
}
