package stability

import (
	"math"
	"testing"
)

// Given generated rows, when both precisions replay, then values and errors agree.
func TestPlateKCompressionPlateKBiaxialPlateCriticalStressReplay(t *testing.T) {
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
		{"plate_free", "plate_k_compression_free_edge", func(a []T) ([]T, error) { v, e := PlateKCompressionFreeEdge(a[0], a[1]); return []T{v}, e }, 30, 6},
	} {
		r := replay(t, tc.group, tc.name, "-", tc.fn)
		t.Logf("%s float32=%v: %+v", tc.name, is32[T](), r)
		require(t, r.Rows == tc.rows && r.ErrorRows == tc.errors, tc.name, r)
	}
}

// Given whole and intermediate ratios, when compressed, then k is four or greater.
func TestPlateKCompressionWholeNumbersAndLowerBound(t *testing.T) {
	for m := 1.0; m <= 5; m++ {
		v := value(PlateKCompression(m))
		near(t, v[0], 4, 8*epsilon[float64]())
		near(t, v[1], m, 8*epsilon[float64]())
	}
	for step := 0; step < 50; step++ {
		a := 0.2 + (20-0.2)*float64(step)/49
		require(t, value(PlateKCompression(a))[0] >= 4, a)
	}
}

// Given adjacent modes, when crossing their common ratio, then k stays continuous.
func TestPlateKCompressionContinuousAcrossACrossing(t *testing.T) {
	for m := 1.0; m <= 5; m++ {
		cross := math.Sqrt(m * (m + 1))
		below := value(PlateKCompression(cross * (1 - 1e-12)))
		above := value(PlateKCompression(cross * (1 + 1e-12)))
		near(t, below[0], above[0], 1e-9)
	}
}

// Given phi zero, when biaxial compression runs, then the uniaxial modes agree.
func TestPlateKBiaxialWithPhiZeroMatchesCompression(t *testing.T) {
	for _, a := range []float64{0.5, 1, 1.5, 2, 3, 7.5, 10, 20} {
		c, b := value(PlateKCompression(a)), value(PlateKBiaxial(a, 0))
		for i := range c {
			near(t, b[i], c[i], 8*epsilon[float64]()*math.Abs(c[i]))
		}
	}
}

// Given clamped edges, when aspect ratios grow, then bounds and the long plate limit hold.
func TestPlateKCompressionClampedProperties(t *testing.T) {
	clampedProperties[float64](t)
	clampedProperties[float32](t)
}

func clampedProperties[T Float](t *testing.T) {
	for _, a := range []float64{0.2, 0.4, 0.66, 1, 1.5, 2, 5, 10, 20, 1000} {
		alpha := T(a)
		v, s := value(PlateKCompressionClamped(alpha)), value(PlateKCompression(alpha))
		require(t, v[0] >= T(6.97) && v[0] > s[0] && v[1] >= 1 && floor(v[1]) == v[1], a, v, s)
		q := fromF64[T](math.Pi/2) / (alpha / s[1])
		p := fromF64[T](math.Pi)
		w := 2 * (T((p/2)*(p/2)) + T(q*q)) / (p * q)
		require(t, abs(T(w*w)-s[0]) <= 32*epsilon[T]()*s[0], a, w, s)
	}
	long, square := value(PlateKCompressionClamped(T(1000))), value(PlateKCompressionClamped(T(1)))
	require(t, long[0] < square[0] && long[0] < T(6.98), long, square)
	require(t, errorMatches("NotConverged", errorOf(PlateKCompressionClamped(2/epsilon[T]()))), "mode overflow")
	for _, a := range []T{fromF64[T](choose(is32[T](), math.SmallestNonzeroFloat32, math.SmallestNonzeroFloat64)), fromF64[T](choose(is32[T](), 0x1p-126, 0x1p-1022)), fromF64[T](choose(is32[T](), math.MaxFloat32, math.MaxFloat64))} {
		require(t, errorMatches("NotFinite", errorOf(PlateKCompressionClamped(a))), a)
	}
	v := value(PlateKCompressionClamped(T(10000)))
	require(t, v[0] >= T(6.97) && v[0] < T(6.98) && v[1] >= T(10000)/T(0.7), v)
}

// Given a free edge, when alpha increases, then k decreases toward its elastic limit.
func TestPlateKCompressionFreeEdgeProperties(t *testing.T) {
	freeProperties[float64](t)
	freeProperties[float32](t)
}

func freeProperties[T Float](t *testing.T) {
	for _, n := range []float64{0, 0.3, 0.5} {
		nu, previous := T(n), fromF64[T](math.Inf(1))
		for _, a := range []float64{1, 2, 5, 20, 1000, 1e6} {
			alpha := T(a)
			k := value(PlateKCompressionFreeEdge(alpha, nu))
			require(t, k < previous && k > 1/(alpha*alpha) && k < value(PlateKCompression(alpha))[0], a, nu, k)
			previous = k
		}
		limit := 6 * (1 - float64(nu)) / (math.Pi * math.Pi)
		near(t, float64(previous), limit, 0.05*limit)
	}
	for _, a := range []T{T(0.1), 1, T(1e6)} {
		for _, nu := range []T{T(-0.5), -epsilon[T]()} {
			require(t, errorMatches("InvalidInput:nu", errorOf(PlateKCompressionFreeEdge(a, nu))), a, nu)
		}
	}
}

// Given invalid or closed-bound inputs, when checked, then errors name the first argument and bounds pass.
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
		{errorOf(PlateKBiaxial(0.0, math.NaN())), "alpha"},
		{errorOf(PlateCriticalStress(4.0, 0, math.NaN(), 0, 0)), "e"},
		{errorOf(PlateCriticalStress(4.0, 2e5, math.NaN(), 0, 0)), "nu"},
		{errorOf(PlateCriticalStress(4.0, 2e5, 0.3, 1, 0)), "b"},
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
