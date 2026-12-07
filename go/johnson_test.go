package stability

import (
	"errors"
	"math"
	"testing"
)

// Given generated rows, when both types replay, then O/X values and error names agree.
func TestJohnsonTransitionJohnsonStressRankineStressTangentModulusTangentModulusStressReplay(t *testing.T) {
	johnsonReplay[float64](t)
	johnsonReplay[float32](t)
}

func johnsonReplay[T Float](t *testing.T) {
	for _, tc := range []struct {
		group, name  string
		fn           func([]T) (T, error)
		rows, errors int
	}{
		{"cases", "johnson_transition", func(a []T) (T, error) { return JohnsonTransition(a[0], a[1]) }, 8, choose(is32[T](), 3, 2)},
		{"cases", "johnson_stress", func(a []T) (T, error) { return JohnsonStress(a[0], a[1], a[2]) }, 19, 3},
		{"cases", "rankine_stress", func(a []T) (T, error) { return RankineStress(a[0], a[1], a[2]) }, 19, 3},
		{"tangent_modulus", "tangent_modulus", func(a []T) (T, error) { return TangentModulus(a[0], a[1], a[2], a[3]) }, 130, 22},
		{"tangent_modulus", "tangent_modulus_stress", func(a []T) (T, error) { return TangentModulusStress(a[0], a[1], a[2], a[3]) }, 149, 23},
	} {
		r := replay(t, tc.group, tc.name, "-", func(a []T) ([]T, error) { v, err := tc.fn(a); return []T{v}, err })
		t.Logf("%s float32=%v: %+v", tc.name, is32[T](), r)
		if tc.rows > 0 {
			require(t, r.Rows == tc.rows && r.ErrorRows == tc.errors, tc.name, r)
		}
	}
}

// Given zero slenderness, when stresses run, then they equal the yield stress exactly.
func TestJohnsonStressRankineStressAtZeroSlendernessIsTheYieldStress(t *testing.T) {
	for _, sy := range []float64{1, 250, 355, 240e6} {
		require(t, value(JohnsonStress(sy, 200000, 0)) == sy, sy)
		require(t, value(RankineStress(sy, 200000, 0)) == sy, sy)
	}
}

// Given the transition, when sampled on either side, then values and slopes meet Euler.
func TestJohnsonTransitionJohnsonStressParabolaMeetsEulerAtTheTransition(t *testing.T) {
	for _, pair := range [][2]float64{{250, 200000}, {355, 210000}, {1, 1}} {
		sy, e := pair[0], pair[1]
		lt := value(JohnsonTransition(sy, e))
		at := value(JohnsonStress(sy, e, lt))
		near(t, at, sy/2, 8*epsilon[float64]()*sy)
		left := value(JohnsonStress(sy, e, math.Nextafter(lt, 0)))
		right := value(EulerStress(e, math.Nextafter(lt, math.Inf(1))))
		near(t, left, right, 1e-9*sy)
		h := lt * 1e-4
		slopeJ := (at - value(JohnsonStress(sy, e, lt-h))) / h
		slopeE := (value(EulerStress(e, lt+h)) - value(EulerStress(e, lt))) / h
		want := -sy / lt
		near(t, slopeJ, want, 1e-3*math.Abs(want))
		near(t, slopeE, want, 1e-3*math.Abs(want))
	}
}

// Given positive slenderness, when Rankine runs, then it is below yield and Euler.
func TestRankineStressIsBelowYieldAndEuler(t *testing.T) {
	for _, lam := range []float64{1, 50, 100, 300} {
		s := value(RankineStress(250.0, 200000, lam))
		require(t, s < 250 && s < value(EulerStress(200000.0, lam)), lam, s)
	}
}

// Given a Ramberg-Osgood curve, when slenderness rises, then stress falls and equilibrium holds.
func TestTangentModulusTangentModulusStressLimitsMonotonicityAndEquilibrium(t *testing.T) {
	tangentProperties[float64](t)
	tangentProperties[float32](t)
}

func tangentProperties[T Float](t *testing.T) {
	e, sy := T(200000), T(250)
	for _, n := range []T{1.01, 2, 5, 10, 25, 50} {
		require(t, value(TangentModulus(e, sy, n, 0)) == e, "zero stress", n)
		previous := T(math.Inf(1))
		for _, lam := range []T{5, 10, 30, 50, 100, 200, 300} {
			stress := value(TangentModulusStress(e, sy, n, lam))
			require(t, stress > 0 && stress < previous && stress <= value(EulerStress(e, lam)), n, lam, stress)
			et := value(TangentModulus(e, sy, n, stress))
			q := fromF64[T](math.Pi) / lam
			require(t, abs(stress-q*q*et) <= 256*epsilon[T]()*stress, n, lam, stress)
			previous = stress
		}
	}
}

// Given invalid arguments, when called, then errors.As exposes the first Rust input and reason.
func TestJohnsonTransitionJohnsonStressRankineStressInputErrorsNameTheArgument(t *testing.T) {
	johnsonInputs[float64](t)
	johnsonInputs[float32](t)
}

func johnsonInputs[T Float](t *testing.T) {
	for _, bad := range []T{0, -1, T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))} {
		reason := choose(isFinite(bad), "must be finite and greater than 0", "must be finite")
		johnsonInputError(t, errorOf(JohnsonTransition(bad, T(0))), "yield_stress", reason)
		johnsonInputError(t, errorOf(JohnsonTransition(T(250), bad)), "e", reason)
		for _, fn := range []func(T, T, T) (T, error){JohnsonStress[T], RankineStress[T]} {
			johnsonInputError(t, errorOf(fn(bad, T(0), T(-1))), "yield_stress", reason)
			johnsonInputError(t, errorOf(fn(T(250), bad, T(-1))), "e", reason)
			if bad != 0 {
				why := choose(isFinite(bad), "must be finite and not negative", "must be finite")
				johnsonInputError(t, errorOf(fn(T(250), T(200000), bad)), "slenderness", why)
			}
		}
	}
	huge := fromF64[T](choose(is32[T](), math.MaxFloat32, math.MaxFloat64))
	tiny := fromF64[T](choose(is32[T](), 1e-45, 5e-324))
	require(t, errors.Is(errorOf(JohnsonTransition(tiny, huge)), ErrNotFinite), "transition overflow")
	require(t, errors.Is(errorOf(JohnsonStress(tiny, huge, T(0))), ErrNotFinite), "transition before branch")
}

// Given equal largest finite yield and E, when Johnson transition runs for both types,
// then the result is a finite pi*sqrt(2) within the route bound.
func TestJohnsonTransitionEqualLargestFiniteStaysFinite(t *testing.T) {
	johnsonLargest[float64](t)
	johnsonLargest[float32](t)
}

func johnsonLargest[T Float](t *testing.T) {
	huge := fromF64[T](choose(is32[T](), math.MaxFloat32, math.MaxFloat64))
	got, err := JohnsonTransition(huge, huge)
	require(t, err == nil, err)
	want := math.Pi * math.Sqrt2
	tol := choose(is32[T](), 1.2e-7, 2.3e-16) * 4 * want
	require(t, math.Abs(float64(got)-want) <= tol, got, want)
}

func johnsonInputError(t *testing.T, err error, name, reason string) {
	t.Helper()
	var input *InvalidInputError
	require(t, errors.As(err, &input), err)
	require(t, input.Name == name && input.Reason == reason, input, name, reason)
}
