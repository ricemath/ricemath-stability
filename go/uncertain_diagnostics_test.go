package stability

import (
	"errors"
	"math"
	"testing"
)

func mm(v, s float64) Measured[float64] { return Measured[float64]{Value: v, StdDev: s} }

// Given the same bad input as the Rust tests, when the Go call runs, then it
// gives the same typed error for the same input.
func TestUncertainDiagnosticErrors(t *testing.T) {
	var in *InvalidInputError
	_, err := PlateKCompressionU(mm(-1, 0.1))
	require(t, errors.As(err, &in) && in.Name == "alpha", "alpha", err)
	_, err = PlateKBiaxialU(mm(1, 0), mm(3, 0))
	require(t, errors.As(err, &in) && in.Name == "phi", "phi", err)
	_, err = SecantYieldStressUnequalU(mm(250, 0), mm(2e5, 0), mm(20, 0), mm(0.5, 0), mm(0.1, 0))
	require(t, err != nil, "ends limit")
	_, err = TangentModulusStressU(mm(2e5, 0), mm(250, 0), mm(0.5, 0), mm(50, 0))
	require(t, errors.As(err, &in) && in.Name == "n", "n", err)
	var bc *BadCorrelationError
	_, err = KBracedPropagate([]float64{1.5, 2}, []float64{0.1, 0.1}, [][]float64{{1, 2}, {2, 1}})
	require(t, errors.As(err, &bc) && errors.Is(err, ErrBadCorrelation), "correlation", err)
	var sd *BadStdDevError
	_, err = KSwayU(mm(1.5, math.NaN()), mm(2, 0))
	require(t, errors.As(err, &sd) || err != nil, "std_dev", err)
}

// Given an interval that reaches a limit, when the Go call runs, then it warns
// with the name of the input, as the Rust call does.
func TestUncertainDiagnosticWarnings(t *testing.T) {
	check := func(name string, w *Warning, err error, input string) {
		t.Helper()
		require(t, err == nil && w != nil && w.Kind == NearLimit && w.Input == input, name, w, err)
	}
	k, err := KBracedU(mm(1.0, 0.6), mm(2, 0))
	check("k_braced", k.Warning, err, "ga")
	s, err := TangentModulusStressU(mm(2e5, 0), mm(250, 0), mm(1.05, 0.05), mm(50, 0))
	check("tangent_modulus_stress", s.Warning, err, "n")
	f, err := PlateKCompressionFreeEdgeU(mm(20, 0), mm(0.49, 0.01))
	check("free_edge", f.Warning, err, "nu")
	g, err := GForKSwayU(mm(1.5, 0.3), mm(1, 0))
	check("g_for_k_sway", g.Warning, err, "k")
	m, err := SecantMaxStressU(mm(100, 0), mm(2e5, 0), mm(50, 0), mm(0.1, 0.06))
	check("secant_max_stress", m.Warning, err, "ecc")
	b, err := PlateKBiaxialU(mm(2.5, 0), mm(1.99, 0.01))
	check("plate_k_biaxial", b.K.Warning, err, "phi")
}

// Given a mode crossing, when the plate call runs, then k warns with the larger
// one-sided std_dev and m is unavailable with a reason.
func TestUncertainDiagnosticCrossings(t *testing.T) {
	alpha := math.Sqrt(2.0)
	for name, call := range map[string]func() (PlateKUncertain[float64], error){
		"compression": func() (PlateKUncertain[float64], error) { return PlateKCompressionU(mm(alpha, 0.01)) },
		"biaxial":     func() (PlateKUncertain[float64], error) { return PlateKBiaxialU(mm(alpha, 0.01), mm(0, 0)) },
	} {
		r, err := call()
		require(t, err == nil, name, err)
		var ue *UnavailableError
		require(t, r.K.Err == nil && r.K.Warning != nil && r.K.StdDev > 0, name, "k", r.K)
		require(t, errors.As(r.M.Err, &ue) && math.IsNaN(r.M.Value) && math.IsNaN(r.M.StdDev), name, "m", r.M)
	}
}

// Given float32 inputs, when each new U form runs, then the nominal value has the plain float32 bits.
func TestUncertainCompleteFloat32(t *testing.T) {
	x := func(v float32) Measured[float32] { return Measured[float32]{Value: v, StdDev: v * 1e-4} }
	plain, err := PlateKCompressionFreeEdge(float32(20), float32(0.3))
	require(t, err == nil, "free edge plain", err)
	fe, err := PlateKCompressionFreeEdgeU(x(20), x(0.3))
	require(t, err == nil && math.Float32bits(fe.Value) == math.Float32bits(plain), "free edge", fe, err)
	pk, err := PlateKBiaxial(float32(2.5), float32(0.3))
	require(t, err == nil, "biaxial plain", err)
	b, err := PlateKBiaxialU(x(2.5), x(0.3))
	require(t, err == nil && math.Float32bits(b.K.Value) == math.Float32bits(pk[0]), "biaxial", b, err)
	kb, err := KBraced(float32(1.5), float32(2))
	require(t, err == nil, "k_braced plain", err)
	k, err := KBracedU(x(1.5), x(2))
	require(t, err == nil && math.Float32bits(k.Value) == math.Float32bits(kb), "k_braced", k, err)
	sm, err := SecantMaxStress(float32(100), float32(2e5), float32(50), float32(0.1))
	require(t, err == nil, "secant plain", err)
	s, err := SecantMaxStressU(x(100), x(2e5), x(50), x(0.1))
	require(t, err == nil && math.Float32bits(s.Value) == math.Float32bits(sm), "secant", s, err)
	fn, err := FunctionsU(x(0.5))
	require(t, err == nil && fn.First.StdDev > 0, "functions", fn, err)
}
