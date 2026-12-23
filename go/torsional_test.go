package stability

import (
	"io/fs"
	"regexp"
	"strings"
	"testing"
)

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
		data, err := fs.ReadFile(repoDir(t, "src"), module+".rs")
		require(t, err == nil, module, err)
		source, _, _ := strings.Cut(string(data), "#[cfg(test)]")
		for _, match := range declaration.FindAllStringSubmatch(source, -1) {
			name := match[1]
			// The uncertain forms (_u, _propagate, new_u) have no Go port yet; the later Go row adds them.
			if strings.HasSuffix(name, "_u") || strings.HasSuffix(name, "_propagate") {
				continue
			}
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
