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
	pending := make(map[string]bool, len(pendingGo))
	for _, name := range pendingGo {
		pending[name] = true
	}
	seenPending := make(map[string]bool)
	declaration := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)`)
	for _, module := range []string{"alignment", "beamcolumn", "euler", "johnson", "ltb", "plate", "secant", "torsional"} {
		data, err := fs.ReadFile(repoDir(t, "src"), module+".rs")
		require(t, err == nil, module, err)
		source, _, _ := strings.Cut(string(data), "#[cfg(test)]")
		for _, match := range declaration.FindAllStringSubmatch(source, -1) {
			name := match[1]
			// A Rust function that Go does not have yet must be named in pendingGo.
			if pending[name] {
				seenPending[name] = true
				require(t, ports[name] == nil, "pendingGo name has a Go port", name)
				continue
			}
			require(t, !seen[name], "duplicate Rust API", name)
			seen[name] = true
			require(t, ports[name] != nil, "missing Go port", name)
		}
	}
	require(t, len(ports) == 40 && len(seen) == len(ports), "API counts", len(seen), len(ports))
	for _, name := range pendingGo {
		require(t, seenPending[name], "pendingGo name is no longer in Rust", name)
	}
	for name := range ports {
		require(t, seen[name], "map entry without Rust API", name)
	}
}

// pendingGo names each Rust function with the ending _u or _propagate that Go does not have
// yet. The Go row for uncertain numbers adds the Go functions and empties this list.
var pendingGo = []string{
	"amplification_end_moments_propagate",
	"amplification_end_moments_u",
	"amplification_fixed_point_load_propagate",
	"amplification_fixed_point_load_u",
	"amplification_fixed_uniform_end_propagate",
	"amplification_fixed_uniform_end_u",
	"amplification_fixed_uniform_mid_propagate",
	"amplification_fixed_uniform_mid_u",
	"amplification_point_load_propagate",
	"amplification_point_load_u",
	"amplification_uniform_load_propagate",
	"amplification_uniform_load_u",
	"deflection_amplification_fixed_point_load_propagate",
	"deflection_amplification_fixed_point_load_u",
	"deflection_amplification_fixed_uniform_load_propagate",
	"deflection_amplification_fixed_uniform_load_u",
	"deflection_amplification_point_load_propagate",
	"deflection_amplification_point_load_u",
	"deflection_amplification_uniform_load_propagate",
	"deflection_amplification_uniform_load_u",
	"flexural_torsional_load_propagate",
	"flexural_torsional_load_u",
	"flexural_torsional_symmetric_propagate",
	"flexural_torsional_symmetric_u",
	"g_for_k_braced_propagate",
	"g_for_k_braced_u",
	"g_for_k_sway_propagate",
	"g_for_k_sway_u",
	"johnson_stress_propagate",
	"johnson_stress_u",
	"johnson_transition_propagate",
	"johnson_transition_u",
	"k_braced_propagate",
	"k_braced_u",
	"k_sway_propagate",
	"k_sway_u",
	"ltb_length_propagate",
	"ltb_length_u",
	"ltb_moment_monosymmetric_propagate",
	"ltb_moment_monosymmetric_u",
	"ltb_moment_propagate",
	"ltb_moment_u",
	"plate_critical_stress_propagate",
	"plate_critical_stress_u",
	"plate_k_biaxial_propagate",
	"plate_k_biaxial_u",
	"plate_k_compression_clamped_propagate",
	"plate_k_compression_clamped_u",
	"plate_k_compression_free_edge_propagate",
	"plate_k_compression_free_edge_u",
	"plate_k_compression_propagate",
	"plate_k_compression_u",
	"rankine_stress_propagate",
	"rankine_stress_u",
	"secant_max_stress_propagate",
	"secant_max_stress_u",
	"secant_max_stress_unequal_propagate",
	"secant_max_stress_unequal_u",
	"secant_yield_stress_propagate",
	"secant_yield_stress_u",
	"secant_yield_stress_unequal_propagate",
	"secant_yield_stress_unequal_u",
	"stability_functions_propagate",
	"stability_functions_u",
	"tangent_modulus_propagate",
	"tangent_modulus_stress_propagate",
	"tangent_modulus_stress_u",
	"tangent_modulus_u",
	"torsional_load_propagate",
	"torsional_load_u",
}
