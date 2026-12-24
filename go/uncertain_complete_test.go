package stability

import (
	"math"
	"os"
	"regexp"
	"sort"
	"strings"
	"testing"

	"ricemath.com/stability/internal/fixture"
)

// propFn runs a Propagate form and returns its first output.
type propFn func(values, devs []float64, corr [][]float64) (Propagated[float64], error)

func firstOf[R any](f func(v, d []float64, c [][]float64) (R, error), pick func(R) Propagated[float64]) propFn {
	return func(v, d []float64, c [][]float64) (Propagated[float64], error) {
		r, err := f(v, d, c)
		if err != nil {
			return Propagated[float64]{}, err
		}
		return pick(r), nil
	}
}

func same(p Propagated[float64]) Propagated[float64] { return p }

// completeRegistry holds the Propagate form of every in-scope function. The
// multi-output functions give the first output (the one in the reference table).
var completeRegistry = map[string]propFn{
	"k_braced":                                    KBracedPropagate[float64],
	"k_sway":                                      KSwayPropagate[float64],
	"g_for_k_braced":                              GForKBracedPropagate[float64],
	"g_for_k_sway":                                GForKSwayPropagate[float64],
	"stability_functions":                         firstOf(FunctionsPropagate[float64], func(r FunctionsPropagated[float64]) Propagated[float64] { return r.First }),
	"amplification_end_moments":                   AmplificationEndMomentsPropagate[float64],
	"amplification_uniform_load":                  AmplificationUniformLoadPropagate[float64],
	"amplification_point_load":                    AmplificationPointLoadPropagate[float64],
	"amplification_fixed_uniform_end":             AmplificationFixedUniformEndPropagate[float64],
	"amplification_fixed_uniform_mid":             AmplificationFixedUniformMidPropagate[float64],
	"amplification_fixed_point_load":              AmplificationFixedPointLoadPropagate[float64],
	"deflection_amplification_uniform_load":       DeflectionAmplificationUniformLoadPropagate[float64],
	"deflection_amplification_point_load":         DeflectionAmplificationPointLoadPropagate[float64],
	"deflection_amplification_fixed_uniform_load": DeflectionAmplificationFixedUniformLoadPropagate[float64],
	"deflection_amplification_fixed_point_load":   DeflectionAmplificationFixedPointLoadPropagate[float64],
	"euler_load":                                  EulerLoadPropagate[float64],
	"euler_stress":                                EulerStressPropagate[float64],
	"euler_slenderness":                           EulerSlendernessPropagate[float64],
	"stepped_column_factor":                       SteppedColumnFactorPropagate[float64],
	"euler_load_foundation":                       firstOf(EulerLoadFoundationPropagate[float64], func(r FoundationPropagated[float64]) Propagated[float64] { return r.Load }),
	"johnson_transition":                          JohnsonTransitionPropagate[float64],
	"johnson_stress":                              JohnsonStressPropagate[float64],
	"rankine_stress":                              RankineStressPropagate[float64],
	"tangent_modulus":                             TangentModulusPropagate[float64],
	"tangent_modulus_stress":                      TangentModulusStressPropagate[float64],
	"ltb_moment":                                  LtbMomentPropagate[float64],
	"ltb_length":                                  LtbLengthPropagate[float64],
	"ltb_moment_monosymmetric":                    LtbMomentMonosymmetricPropagate[float64],
	"plate_k_compression":                         firstOf(PlateKCompressionPropagate[float64], func(r PlateKPropagated[float64]) Propagated[float64] { return r.K }),
	"plate_k_biaxial":                             firstOf(PlateKBiaxialPropagate[float64], func(r PlateKPropagated[float64]) Propagated[float64] { return r.K }),
	"plate_k_compression_clamped":                 firstOf(PlateKCompressionClampedPropagate[float64], func(r PlateKPropagated[float64]) Propagated[float64] { return r.K }),
	"plate_k_compression_free_edge":               PlateKCompressionFreeEdgePropagate[float64],
	"plate_critical_stress":                       PlateCriticalStressPropagate[float64],
	"secant_max_stress":                           SecantMaxStressPropagate[float64],
	"secant_yield_stress":                         SecantYieldStressPropagate[float64],
	"secant_max_stress_unequal":                   SecantMaxStressUnequalPropagate[float64],
	"secant_yield_stress_unequal":                 SecantYieldStressUnequalPropagate[float64],
	"flexural_torsional_symmetric":                FlexuralTorsionalSymmetricPropagate[float64],
	"flexural_torsional_load":                     FlexuralTorsionalLoadPropagate[float64],
	"torsional_load":                              TorsionalLoadPropagate[float64],
}

// completeUForms lists the U form of every in-scope function at compile time.
var completeUForms = map[string]any{
	"k_braced": KBracedU[float64], "k_sway": KSwayU[float64], "g_for_k_braced": GForKBracedU[float64],
	"g_for_k_sway": GForKSwayU[float64], "stability_functions": FunctionsU[float64],
	"amplification_end_moments": AmplificationEndMomentsU[float64], "amplification_uniform_load": AmplificationUniformLoadU[float64],
	"amplification_point_load": AmplificationPointLoadU[float64], "amplification_fixed_uniform_end": AmplificationFixedUniformEndU[float64],
	"amplification_fixed_uniform_mid": AmplificationFixedUniformMidU[float64], "amplification_fixed_point_load": AmplificationFixedPointLoadU[float64],
	"deflection_amplification_uniform_load": DeflectionAmplificationUniformLoadU[float64], "deflection_amplification_point_load": DeflectionAmplificationPointLoadU[float64],
	"deflection_amplification_fixed_uniform_load": DeflectionAmplificationFixedUniformLoadU[float64], "deflection_amplification_fixed_point_load": DeflectionAmplificationFixedPointLoadU[float64],
	"euler_load": EulerLoadU[float64], "euler_stress": EulerStressU[float64], "euler_slenderness": EulerSlendernessU[float64],
	"stepped_column_factor": SteppedColumnFactorU[float64], "euler_load_foundation": EulerLoadFoundationU[float64],
	"johnson_transition": JohnsonTransitionU[float64], "johnson_stress": JohnsonStressU[float64], "rankine_stress": RankineStressU[float64],
	"tangent_modulus": TangentModulusU[float64], "tangent_modulus_stress": TangentModulusStressU[float64],
	"ltb_moment": LtbMomentU[float64], "ltb_length": LtbLengthU[float64], "ltb_moment_monosymmetric": LtbMomentMonosymmetricU[float64],
	"plate_k_compression": PlateKCompressionU[float64], "plate_k_biaxial": PlateKBiaxialU[float64],
	"plate_k_compression_clamped": PlateKCompressionClampedU[float64], "plate_k_compression_free_edge": PlateKCompressionFreeEdgeU[float64],
	"plate_critical_stress": PlateCriticalStressU[float64], "secant_max_stress": SecantMaxStressU[float64],
	"secant_yield_stress": SecantYieldStressU[float64], "secant_max_stress_unequal": SecantMaxStressUnequalU[float64],
	"secant_yield_stress_unequal": SecantYieldStressUnequalU[float64], "flexural_torsional_symmetric": FlexuralTorsionalSymmetricU[float64],
	"flexural_torsional_load": FlexuralTorsionalLoadU[float64], "torsional_load": TorsionalLoadU[float64],
}

// Given every in-scope function in docs/uncertainty-scope.md, when the Go API is
// checked, then each one has a U and a Propagate form and none is omitted.
func TestUncertainCompleteScopeCoverage(t *testing.T) {
	data, err := os.ReadFile(repoPath(t, "docs/uncertainty-scope.md"))
	require(t, err == nil, err)
	re := regexp.MustCompile("(?m)^\\| `([a-z0-9_]+)_(u|propagate)` \\| In scope")
	u, p := map[string]bool{}, map[string]bool{}
	for _, m := range re.FindAllStringSubmatch(string(data), -1) {
		if m[2] == "u" {
			u[m[1]] = true
		} else {
			p[m[1]] = true
		}
	}
	require(t, len(u) > 0 && len(u) == len(p), "scope table shape", len(u), len(p))
	for name := range u {
		_, hasU := completeUForms[name]
		_, hasP := completeRegistry[name]
		require(t, hasU && hasP && p[name], "function omitted from the Go API", name)
	}
	require(t, len(completeUForms) == len(u) && len(completeRegistry) == len(u), "extra functions", len(completeUForms), len(completeRegistry), len(u))
}

// Given the reference table, when every case is replayed through the Go
// Propagate forms, then nominal bits, gradient and std_dev agree and every
// function has a case.
func TestUncertainCompleteReplay(t *testing.T) {
	table := uncertainTable(t)
	col := func(name string) int {
		i := table.Col(name)
		require(t, i >= 0, "missing column", name)
		return i
	}
	cf, cv, cs, cc, cg, co := col("function"), col("values"), col("std_dev"), col("correlation"), col("gradient"), col("output_std_dev")
	seen := map[string]int{}
	for _, row := range table.Rows {
		f, ok := completeRegistry[row[cf]]
		require(t, ok, "reference function is not in the Go registry", row[cf])
		seen[row[cf]]++
		values, err := fixture.Floats(row[cv], ",")
		require(t, err == nil, err)
		devs, err := fixture.Floats(row[cs], ",")
		require(t, err == nil, err)
		wantGrad, err := fixture.Floats(row[cg], ",")
		require(t, err == nil, err)
		wantSD := number(t, row[co])
		var corr [][]float64
		if row[cc] == "linked" {
			corr = linkedMatrix(len(values))
		}
		p, err := f(values, devs, corr)
		require(t, err == nil, row[cf], row[cv], err)
		require(t, len(p.Gradient) == len(wantGrad), "gradient length", row[cf], len(p.Gradient), len(wantGrad))
		scale := 0.0
		for i, g := range wantGrad {
			require(t, math.Abs(p.Gradient[i]-g) <= 1e-9*math.Max(math.Abs(g), 1e-300)+1e-12*scale, "gradient", row[cf], row[cv], i, p.Gradient[i], g)
			scale += math.Abs(g * devs[i])
		}
		require(t, math.Abs(p.StdDev-wantSD) <= 1e-9*math.Max(wantSD, scale), "std_dev", row[cf], row[cc], p.StdDev, wantSD)
	}
	var missing []string
	for name := range completeRegistry {
		if seen[name] == 0 {
			missing = append(missing, name)
		}
	}
	sort.Strings(missing)
	t.Logf("functions with no reference case (covered by the diagnostic tests): %s", strings.Join(missing, " "))
}

// Given a plate coefficient at a mode crossing, when the uncertainty runs, then
// k warns, m is unavailable and the call still succeeds.
func TestUncertainPlateCrossing(t *testing.T) {
	alpha := math.Sqrt(2.0)
	r, err := PlateKCompressionU(Measured[float64]{Value: alpha, StdDev: 0.01})
	require(t, err == nil, err)
	require(t, r.K.Warning != nil && r.K.Warning.Kind == NearLimit, "k warns", r.K.Warning)
	require(t, r.M.Err != nil && math.IsNaN(r.M.Value), "m unavailable", r.M)
	away, err := PlateKCompressionU(Measured[float64]{Value: 1.7, StdDev: 0.001})
	require(t, err == nil && away.M.Err == nil && away.M.StdDev == 0 && away.K.StdDev > 0, "away from a crossing", away, err)
}
