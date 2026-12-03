package stability

import (
	"math"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// Given generated rows, when both precisions replay, then O/X values and error names agree.
func TestTorsionalLoadFlexuralTorsionalSymmetricFlexuralTorsionalLoadReplay(t *testing.T) {
	torsionalReplay[float64](t)
	torsionalReplay[float32](t)
}

func torsionalReplay[T Float](t *testing.T) {
	for _, tc := range []struct {
		name string
		fn   func([]T) (T, error)
		rows int
	}{
		{"torsional_load", func(a []T) (T, error) { return TorsionalLoad(a[0], a[1], a[2], a[3], a[4], a[5]) }, 10},
		{"flexural_torsional_symmetric", func(a []T) (T, error) { return FlexuralTorsionalSymmetric(a[0], a[1], a[2]) }, 11},
		{"flexural_torsional_load", func(a []T) (T, error) { return FlexuralTorsionalLoad(a[0], a[1], a[2], a[3], a[4], a[5]) }, 11},
	} {
		r := replay(t, "cases", tc.name, "-", func(a []T) ([]T, error) { v, e := tc.fn(a); return []T{v}, e })
		t.Logf("%s float32=%v: %+v", tc.name, is32[T](), r)
		require(t, r.Rows == tc.rows && r.ErrorRows == 4, tc.name, r)
	}
}

// Given no offsets, when loads couple, then the exact minimum is returned.
func TestFlexuralTorsionalLoadZeroOffsetsGiveTheMinimumLoadExactly(t *testing.T) {
	for _, r := range [][4]float64{{3, 1, 2, 1}, {1, 4, 2, 10}, {5, 2, 8, 0.5}, {4, 4, 9, 3}, {7, 7, 7, 2}, {0.25, 0.5, 0.125, 100}} {
		p := value(FlexuralTorsionalLoad(r[0], r[1], r[2], 0, 0, r[3]))
		require(t, math.Float64bits(p) == math.Float64bits(fmin(fmin(r[0], r[1]), r[2])), r, p)
	}
	require(t, math.Float32bits(value(FlexuralTorsionalLoad(float32(3), 1.5, 2, 0, 0, 4))) == math.Float32bits(1.5), "float32 minimum")
}

// Given offsets, when coupled, then the load is below each independent load.
func TestFlexuralTorsionalLoadCoupledLoadIsBelowEachFlexuralLoad(t *testing.T) {
	for _, r := range [][6]float64{{3e6, 1e6, 2e6, 20, 30, 80}, {4e6, 1.5e6, 9e5, -35, 12, 60}, {1, 2, 3, 0.5, 0.5, 1}} {
		p := value(FlexuralTorsionalLoad(r[0], r[1], r[2], r[3], r[4], r[5]))
		require(t, p < r[0] && p < r[1] && p < r[2], r, p)
	}
}

// Given full h, when the symmetric root runs, then the smaller load is recovered.
func TestFlexuralTorsionalSymmetricAtFullHIsTheMinimum(t *testing.T) {
	for _, r := range [][2]float64{{3, 5}, {5, 3}, {4, 4}, {1e6, 2.5e6}, {8, 1}, {1, 1e8}} {
		p := value(FlexuralTorsionalSymmetric(r[0], r[1], 1))
		want := fmin(r[0], r[1])
		near(t, p, want, 4*epsilon[float64]()*want)
	}
}

// Given x offset zero, when the cubic runs, then it matches the symmetric root or px.
func TestFlexuralTorsionalLoadZeroXOffsetMatchesTheSymmetricRoot(t *testing.T) {
	for _, r := range [][5]float64{{2e6, 5e6, 1e6, 40, 90}, {3e6, 1e6, 2e6, 30, 80}, {2e6, 1e6, 1e6, 10, 50}, {4, 9, 2, 0, 5}, {8, 3, 5, -2, 4}, {1, 100, 100, 10, 50}, {1e6, 100, 200, 30, 50}, {50, 80, 20, 0.9, 1}, {6, 6, 6, 0, 2}} {
		h := 1 - (r[3]/r[4])*(r[3]/r[4])
		want := fmin(r[0], value(FlexuralTorsionalSymmetric(r[1], r[2], h)))
		got := value(FlexuralTorsionalLoad(r[0], r[1], r[2], 0, r[3], r[4]))
		near(t, got, want, 64*epsilon[float64]()*want)
	}
}

// Given invalid inputs, when checked, then the first invalid argument is named.
func TestTorsionalLoadFlexuralTorsionalSymmetricFlexuralTorsionalLoadInputErrors(t *testing.T) {
	for _, tc := range []struct {
		err  error
		name string
	}{
		{errorOf(TorsionalLoad(1.0, 1, 0, 1, 1, 1)), "j"},
		{errorOf(TorsionalLoad(1.0, 1, 1, -1, 1, 1)), "cw"},
		{errorOf(FlexuralTorsionalSymmetric(1.0, 1, 0)), "h"},
		{errorOf(FlexuralTorsionalSymmetric(1.0, 1, 1.5)), "h"},
		{errorOf(FlexuralTorsionalLoad(1.0, 1, 1, 0, 1, 1)), "r0"},
		{errorOf(FlexuralTorsionalLoad(1.0, 1, 1, 3, 4, 4)), "r0"},
		{errorOf(FlexuralTorsionalLoad(1.0, 1, 1, math.NaN(), 0, 1)), "x0"},
		{errorOf(TorsionalLoad(0.0, 0, 0, -1, 0, 0)), "e"},
		{errorOf(TorsionalLoad(1.0, 0, 0, -1, 0, 0)), "g"},
		{errorOf(TorsionalLoad(1.0, 1, 1, 0, 0, 0)), "l_z"},
		{errorOf(TorsionalLoad(1.0, 1, 1, 0, 1, 0)), "r0"},
		{errorOf(FlexuralTorsionalLoad(1.0, 1, 1, 0, math.Inf(1), 0)), "y0"},
	} {
		require(t, errorMatches("InvalidInput:"+tc.name, tc.err), tc.name, tc.err)
	}
}

// Given public Rust modules, when their function sets are compared, then every API has a compiled Go port.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"k_braced":                                    KBraced[float64],
		"k_sway":                                      KSway[float64],
		"g_for_k_braced":                              GForKBraced[float64],
		"g_for_k_sway":                                GForKSway[float64],
		"stability_functions":                         Functions[float64],
		"amplification_uniform_load":                  AmplificationUniformLoad[float64],
		"amplification_point_load":                    AmplificationPointLoad[float64],
		"amplification_end_moments":                   AmplificationEndMoments[float64],
		"amplification_fixed_uniform_end":             AmplificationFixedUniformEnd[float64],
		"amplification_fixed_uniform_mid":             AmplificationFixedUniformMid[float64],
		"amplification_fixed_point_load":              AmplificationFixedPointLoad[float64],
		"deflection_amplification_uniform_load":       DeflectionAmplificationUniformLoad[float64],
		"deflection_amplification_point_load":         DeflectionAmplificationPointLoad[float64],
		"deflection_amplification_fixed_uniform_load": DeflectionAmplificationFixedUniformLoad[float64],
		"deflection_amplification_fixed_point_load":   DeflectionAmplificationFixedPointLoad[float64],
		"euler_load":                                  EulerLoad[float64],
		"stepped_column_factor":                       SteppedColumnFactor[float64],
		"euler_load_foundation":                       EulerLoadFoundation[float64],
		"euler_stress":                                EulerStress[float64],
		"euler_slenderness":                           EulerSlenderness[float64],
		"johnson_transition":                          JohnsonTransition[float64],
		"johnson_stress":                              JohnsonStress[float64],
		"rankine_stress":                              RankineStress[float64],
		"tangent_modulus":                             TangentModulus[float64],
		"tangent_modulus_stress":                      TangentModulusStress[float64],
		"ltb_moment":                                  LtbMoment[float64],
		"ltb_length":                                  LtbLength[float64],
		"ltb_moment_monosymmetric":                    LtbMomentMonosymmetric[float64],
		"plate_k_compression":                         PlateKCompression[float64],
		"plate_k_biaxial":                             PlateKBiaxial[float64],
		"plate_critical_stress":                       PlateCriticalStress[float64],
		"plate_k_compression_clamped":                 PlateKCompressionClamped[float64],
		"plate_k_compression_free_edge":               PlateKCompressionFreeEdge[float64],
		"secant_max_stress":                           SecantMaxStress[float64],
		"secant_yield_stress":                         SecantYieldStress[float64],
		"secant_max_stress_unequal":                   SecantMaxStressUnequal[float64],
		"secant_yield_stress_unequal":                 SecantYieldStressUnequal[float64],
		"torsional_load":                              TorsionalLoad[float64],
		"flexural_torsional_symmetric":                FlexuralTorsionalSymmetric[float64],
		"flexural_torsional_load":                     FlexuralTorsionalLoad[float64],
	}
	seen := make(map[string]bool)
	declaration := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)`)
	for _, module := range []string{"alignment", "beamcolumn", "euler", "johnson", "ltb", "plate", "secant", "torsional"} {
		data, err := os.ReadFile(filepath.Clean("../src/" + module + ".rs"))
		require(t, err == nil, module, err)
		source, _, _ := strings.Cut(string(data), "#[cfg(test)]")
		for _, match := range declaration.FindAllStringSubmatch(source, -1) {
			name := match[1]
			require(t, !seen[name], "duplicate Rust API", name)
			seen[name] = true
			require(t, ports[name] != nil, "missing Go port", name)
		}
	}
	require(t, len(ports) == 40 && len(seen) == len(ports), "API counts", len(seen), len(ports))
	for name := range ports {
		require(t, seen[name], "map entry without Rust API", name)
	}
}
