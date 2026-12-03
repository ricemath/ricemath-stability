package stability

import (
	"math"
	"testing"
)

func TestPlateKCompressionPlateKBiaxialPlateCriticalStressTorsionalLoadFlexuralTorsionalSymmetricFlexuralTorsionalLoadReplay(t *testing.T) {
	plateReplay[float64](t)
	plateReplay[float32](t)
}

func plateReplay[T Float](t *testing.T) {
	for _, tc := range []struct {
		group, name  string
		fn           func([]T) ([]T, error)
		rows, errors int
	}{
		{"cases", "plate_k_compression", func(a []T) ([]T, error) { v, e := PlateKCompression(a[0]); return v[:], e }, choose(is32[T](), 24, 25), choose(is32[T](), 4, 3)},
		{"cases", "plate_k_biaxial", func(a []T) ([]T, error) { v, e := PlateKBiaxial(a[0], a[1]); return v[:], e }, 73, 3},
		{"cases", "plate_critical_stress", func(a []T) ([]T, error) { v, e := PlateCriticalStress(a[0], a[1], a[2], a[3], a[4]); return []T{v}, e }, 12, 4},
		{"plate_clamped", "plate_k_compression_clamped", func(a []T) ([]T, error) { v, e := PlateKCompressionClamped(a[0]); return v[:], e }, 44, 8},
		{"plate_free", "plate_k_compression_free_edge", func(a []T) ([]T, error) { v, e := PlateKCompressionFreeEdge(a[0], a[1]); return []T{v}, e }, 30, 9},
		{"cases", "torsional_load", func(a []T) ([]T, error) { v, e := TorsionalLoad(a[0], a[1], a[2], a[3], a[4], a[5]); return []T{v}, e }, 10, 4},
		{"cases", "flexural_torsional_symmetric", func(a []T) ([]T, error) { v, e := FlexuralTorsionalSymmetric(a[0], a[1], a[2]); return []T{v}, e }, 11, 4},
		{"cases", "flexural_torsional_load", func(a []T) ([]T, error) {
			v, e := FlexuralTorsionalLoad(a[0], a[1], a[2], a[3], a[4], a[5])
			return []T{v}, e
		}, 11, 4},
	} {
		r := replay(t, tc.group, tc.name, "-", tc.fn)
		t.Logf("%s float32=%v: %+v", tc.name, is32[T](), r)
		require(t, r.Rows == tc.rows && r.ErrorRows == tc.errors, tc.name, r)
	}
}

func TestPlateKCompressionPlateKBiaxialPlateCriticalStressInputs(t *testing.T) {
	for _, a := range []float64{0, -1, math.NaN(), math.Inf(1)} {
		require(t, errorMatches("InvalidInput:alpha", errorOf(PlateKCompression(a))), a)
	}
	for _, tc := range []struct {
		err  error
		name string
	}{
		{errorOf(PlateKBiaxial(1.0, 2.5)), "phi"},
		{errorOf(PlateKBiaxial(1.0, math.NaN())), "phi"},
		{errorOf(PlateCriticalStress(4.0, 2e5, -1, 1, 1)), "nu"},
		{errorOf(PlateCriticalStress(4.0, 2e5, 0.6, 1, 1)), "nu"},
		{errorOf(PlateCriticalStress(4.0, 2e5, 0.3, 0, 1)), "t"},
		{errorOf(PlateCriticalStress(-4.0, 2e5, 0.3, 1, 1)), "k"},
	} {
		require(t, errorMatches("InvalidInput:"+tc.name, tc.err), tc.name, tc.err)
	}
	for _, p := range []float64{2, -1} {
		require(t, errorOf(PlateKBiaxial(1, p)) == nil, p)
	}
	for _, n := range []float64{0.5, -0.5} {
		require(t, errorOf(PlateCriticalStress(4.0, 2e5, n, 1, 1)) == nil, n)
	}
}
