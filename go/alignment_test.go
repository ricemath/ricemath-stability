package stability

import (
	"errors"
	"math"
	"testing"
)

// Rust-to-Go coverage: k_braced -> KBraced, k_sway -> KSway,
// g_for_k_braced -> GForKBraced, g_for_k_sway -> GForKSway,
// stability_functions -> Functions. All Rust alignment properties are ported below.
// Given generated fixtures, when both types replay, then every value and input error agrees.
func TestKBracedKSwayGForKBracedGForKSwayFunctionsReplay(t *testing.T) {
	alignmentReplay[float64](t)
	alignmentReplay[float32](t)
}

func alignmentReplay[T Float](t *testing.T) {
	for _, tc := range []struct {
		group, name  string
		fn           func(T, T) (T, error)
		rows, errors int
	}{
		{"cases", "k_braced", KBraced[T], 40, 4},
		{"cases", "k_sway", KSway[T], 40, 4},
		{"alignment_inverse", "g_for_k_braced", GForKBraced[T], 9, 5},
		{"alignment_inverse", "g_for_k_sway", GForKSway[T], 9, 4},
	} {
		r := replay(t, tc.group, tc.name, "-", func(a []T) ([]T, error) {
			v, err := tc.fn(a[0], a[1])
			return []T{v}, err
		})
		t.Logf("%s float32=%v: %+v", tc.name, is32[T](), r)
		require(t, r.Rows == tc.rows && r.ErrorRows == tc.errors, tc.name, r)
	}
	r := replay(t, "alignment_inverse", "stability_functions", "-", func(a []T) ([]T, error) {
		v, err := Functions(a[0])
		return v[:], err
	})
	t.Logf("Functions float32=%v: %+v", is32[T](), r)
	require(t, r.Rows == 15 && r.ErrorRows == 3, r)
}

// Given swapped ends, when either chart runs, then K is symmetric.
func TestKBracedKSwaySymmetricInTheTwoEnds(t *testing.T) {
	for _, pair := range [][2]float64{{0.3, 4}, {1, 9}} {
		for _, fn := range []func(float64, float64) (float64, error){KBraced[float64], KSway[float64]} {
			near(t, value(fn(pair[0], pair[1])), value(fn(pair[1], pair[0])), 4*epsilon[float64]())
		}
	}
}

// Given equal end restraints, when G rises, then both factors rise.
func TestKBracedKSwayFactorRisesWithEqualEndRestraint(t *testing.T) {
	for _, fn := range []func(float64, float64) (float64, error){KBraced[float64], KSway[float64]} {
		previous := value(fn(0.1, 0.1))
		for _, g := range []float64{0.5, 1, 2, 5, 10} {
			k := value(fn(g, g))
			require(t, k > previous, g, k, previous)
			previous = k
		}
	}
}

// Given limiting finite end restraints, when charts run, then their elastic limits agree.
func TestKBracedKSwayEndLimits(t *testing.T) {
	for _, tc := range []struct {
		fn                  func(float64, float64) (float64, error)
		ga, gb, want, bound float64
	}{
		{KBraced[float64], 1e-9, 1e-9, 0.5, 1e-6},
		{KBraced[float64], 1e9, 1e9, 1, 1e-6},
		{KSway[float64], 1e-9, 1e-9, 1, 1e-6},
		{KSway[float64], 1e-9, 1e9, 2, 1e-3},
	} {
		near(t, value(tc.fn(tc.ga, tc.gb)), tc.want, tc.bound)
	}
}

// Given feasible target K, when inverted and evaluated, then K returns.
func TestGForKBracedGForKSwayRoundTripsAndProperties(t *testing.T) {
	for _, tc := range []struct {
		inverse, forward func(float64, float64) (float64, error)
		pairs            [][2]float64
	}{
		{GForKBraced[float64], KBraced[float64], [][2]float64{{0.6, 0.1}, {0.7, 2}, {0.8, 5}, {0.9, 10}}},
		{GForKSway[float64], KSway[float64], [][2]float64{{1.1, 0.1}, {1.3, 1}, {2, 5}, {2.5, 10}}},
	} {
		for _, pair := range tc.pairs {
			ga := value(tc.inverse(pair[0], pair[1]))
			near(t, value(tc.forward(ga, pair[1])), pair[0], 1e-9)
		}
	}
	require(t, value(Functions(0.0)) == [2]float64{4, 2}, "zero load")
	last := math.Inf(1)
	for i := 0; i < 20; i++ {
		s := value(Functions(float64(i) * 0.19))[0]
		require(t, s < last, i, s, last)
		last = s
	}
}

// Given invalid arguments, when called, then errors.As reports the Rust argument and validation order.
func TestKBracedKSwayBadInputsNameTheArgument(t *testing.T) {
	alignmentInputs[float64](t)
	alignmentInputs[float32](t)
}

func alignmentInputs[T Float](t *testing.T) {
	for _, fn := range []func(T, T) (T, error){KBraced[T], KSway[T]} {
		for _, bad := range []T{0, -2, T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))} {
			for j := 0; j < 2; j++ {
				a := [2]T{1, 1}
				a[j] = bad
				name := choose(j == 0, "ga", "gb")
				reason := choose(isFinite(bad), "must be finite and greater than 0", "must be finite")
				alignmentInputError(t, errorOf(fn(a[0], a[1])), name, reason)
			}
		}
		alignmentInputError(t, errorOf(fn(T(0), T(0))), "ga", "must be finite and greater than 0")
		huge := fromF64[T](choose(is32[T](), math.MaxFloat32, math.MaxFloat64))
		_, err := fn(huge, huge)
		var convergence *NotConvergedError
		require(t, errors.As(err, &convergence), err)
	}
}

func alignmentInputError(t *testing.T, err error, name, reason string) {
	t.Helper()
	var input *InvalidInputError
	require(t, errors.As(err, &input), err)
	require(t, input.Name == name && input.Reason == reason, input, name, reason)
}

func TestGForKBracedGForKSwayFunctionsInputDomains(t *testing.T) {
	inverseInputs[float64](t)
	inverseInputs[float32](t)
}

func inverseInputs[T Float](t *testing.T) {
	for _, tc := range []struct {
		fn     func(T, T) (T, error)
		bads   []T
		reason string
	}{
		{GForKBraced[T], []T{0, 0.5, 1, 2, T(math.NaN()), T(math.Inf(1))}, "must be finite and in (1/2, 1)"},
		{GForKSway[T], []T{0, 0.5, 1, T(math.NaN()), T(math.Inf(1))}, "must be finite and greater than 1"},
	} {
		for _, k := range tc.bads {
			alignmentInputError(t, errorOf(tc.fn(k, T(1))), "k", tc.reason)
			alignmentInputError(t, errorOf(tc.fn(k, T(0))), "k", tc.reason)
		}
		for _, gb := range []T{-1, T(math.NaN()), T(math.Inf(1))} {
			reason := choose(isFinite(gb), "must be finite and greater than 0", "must be finite")
			okK := T(choose(tc.bads[0] == 0 && len(tc.bads) == 6, 0.75, 2))
			alignmentInputError(t, errorOf(tc.fn(okK, gb)), "gb", reason)
		}
	}
	for _, p := range []T{-1, 4, T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))} {
		alignmentInputError(t, errorOf(Functions(p)), "p", "must be finite and in [0, 4)")
	}
	alignmentInputError(t, errorOf(GForKBraced(T(0.6), T(1))), "k", "no positive end restraint gives this K")
	alignmentInputError(t, errorOf(GForKSway(T(1.1), T(100))), "k", "no positive end restraint gives this K")
}

// Given invalid k and gb, when both inverse alignment calls run for both types,
// then k is reported first.
func TestGForKInvalidKReportedBeforeGb(t *testing.T) {
	inverseOrder[float64](t)
	inverseOrder[float32](t)
}

func inverseOrder[T Float](t *testing.T) {
	for _, fn := range []func(T, T) (T, error){GForKBraced[T], GForKSway[T]} {
		var input *InvalidInputError
		require(t, errors.As(errorOf(fn(T(0.25), T(-1))), &input) && input.Name == "k")
	}
	var input *InvalidInputError
	require(t, errors.As(errorOf(GForKBraced(T(0.75), T(0))), &input) && input.Name == "gb")
}
