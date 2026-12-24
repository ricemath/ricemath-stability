package stability

import (
	"math"
	"testing"
)

// Given the functions that have no reference-table case, when the Propagate
// gradient is compared with a central difference of the plain call, then they
// agree. The plain call is the independent oracle here.
func TestUncertainCompleteDifferenceChecks(t *testing.T) {
	cases := []struct {
		name  string
		plain func(v []float64) (float64, error)
		at    []float64
	}{
		{"k_braced", func(v []float64) (float64, error) { return KBraced(v[0], v[1]) }, []float64{1.5, 2.0}},
		{"k_sway", func(v []float64) (float64, error) { return KSway(v[0], v[1]) }, []float64{1.5, 2.0}},
		{"g_for_k_braced", func(v []float64) (float64, error) { return GForKBraced(v[0], v[1]) }, []float64{0.8, 1.0}},
		{"g_for_k_sway", func(v []float64) (float64, error) { return GForKSway(v[0], v[1]) }, []float64{1.8, 1.0}},
		{"stability_functions", func(v []float64) (float64, error) {
			r, err := Functions(v[0])
			return r[0], err
		}, []float64{0.5}},
		{"secant_max_stress", func(v []float64) (float64, error) { return SecantMaxStress(v[0], v[1], v[2], v[3]) }, []float64{100, 200000, 50, 0.1}},
		{"secant_yield_stress", func(v []float64) (float64, error) { return SecantYieldStress(v[0], v[1], v[2], v[3]) }, []float64{250, 200000, 20, 0.1}},
		{"secant_max_stress_unequal", func(v []float64) (float64, error) {
			return SecantMaxStressUnequal(v[0], v[1], v[2], v[3], v[4])
		}, []float64{100, 200000, 50, 0.1, 0.2}},
		{"secant_yield_stress_unequal", func(v []float64) (float64, error) {
			return SecantYieldStressUnequal(v[0], v[1], v[2], v[3], v[4])
		}, []float64{250, 200000, 20, 0.1, 0.2}},
	}
	for _, c := range cases {
		devs := make([]float64, len(c.at))
		p, err := completeRegistry[c.name](c.at, devs, nil)
		require(t, err == nil, c.name, err)
		for i := range c.at {
			h := 1e-6 * math.Max(math.Abs(c.at[i]), 1)
			up, dn := append([]float64(nil), c.at...), append([]float64(nil), c.at...)
			up[i] += h
			dn[i] -= h
			a, e1 := c.plain(up)
			b, e2 := c.plain(dn)
			require(t, e1 == nil && e2 == nil, c.name, e1, e2)
			want := (a - b) / (2 * h)
			require(t, math.Abs(p.Gradient[i]-want) <= 1e-4*math.Max(math.Abs(want), 1e-3), c.name, "gradient", i, p.Gradient[i], want)
		}
	}
}
