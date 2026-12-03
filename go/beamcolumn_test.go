package stability

import (
	"errors"
	"math"
	"testing"
)

// Given generated O/X fixtures, when both types replay, then all values and errors agree.
func TestAmplificationUniformLoadAmplificationPointLoadAmplificationEndMomentsReplay(t *testing.T) {
	beamReplay[float64](t)
	beamReplay[float32](t)
}

func beamReplay[T Float](t *testing.T) {
	for _, tc := range []struct {
		group, name  string
		fn           func(T) (T, error)
		rows, errors int
	}{
		{"cases", "amplification_uniform_load", AmplificationUniformLoad[T], 14, 3},
		{"cases", "amplification_point_load", AmplificationPointLoad[T], 14, 3},
		{"beamcolumn_fixed", "amplification_fixed_uniform_end", AmplificationFixedUniformEnd[T], 16, 4},
		{"beamcolumn_fixed", "amplification_fixed_uniform_mid", AmplificationFixedUniformMid[T], 16, 4},
		{"beamcolumn_fixed", "amplification_fixed_point_load", AmplificationFixedPointLoad[T], 16, 4},
		{"beamcolumn_deflection", "deflection_amplification_uniform_load", DeflectionAmplificationUniformLoad[T], 7, 4},
		{"beamcolumn_deflection", "deflection_amplification_point_load", DeflectionAmplificationPointLoad[T], 7, 4},
		{"beamcolumn_deflection", "deflection_amplification_fixed_uniform_load", DeflectionAmplificationFixedUniformLoad[T], 7, 4},
		{"beamcolumn_deflection", "deflection_amplification_fixed_point_load", DeflectionAmplificationFixedPointLoad[T], 7, 4},
	} {
		r := replay(t, tc.group, tc.name, "-", func(a []T) ([]T, error) {
			v, err := tc.fn(a[0])
			return []T{v}, err
		})
		t.Logf("%s float32=%v: %+v", tc.name, is32[T](), r)
		require(t, r.Rows == tc.rows && r.ErrorRows == tc.errors, tc.name, r)
	}
	r := replay(t, "cases", "amplification_end_moments", "-", func(a []T) ([]T, error) {
		v, err := AmplificationEndMoments(a[0], a[1])
		return []T{v}, err
	})
	t.Logf("end moments float32=%v: %+v", is32[T](), r)
	require(t, r.Rows == 59 && r.ErrorRows == 3, r)
}

// Given zero and increasing loads, when pinned moments run, then limits and monotonicity hold.
func TestAmplificationUniformLoadAmplificationPointLoadAmplificationEndMomentsProperties(t *testing.T) {
	beamPinnedProperties[float64](t)
	beamPinnedProperties[float32](t)
}

func beamPinnedProperties[T Float](t *testing.T) {
	for _, zero := range []T{0, T(math.Copysign(0, -1))} {
		require(t, value(AmplificationUniformLoad(zero)) == 1, zero)
		require(t, value(AmplificationPointLoad(zero)) == 1, zero)
		for _, beta := range []T{-1, 0, 1} {
			require(t, value(AmplificationEndMoments(zero, beta)) == 1, zero, beta)
		}
	}
	previous := [3]T{1, 1, 1}
	for _, load := range []float64{0.1, 0.3, 0.5, 0.7, 0.9} {
		p := T(load)
		values := [3]T{value(AmplificationUniformLoad(p)), value(AmplificationPointLoad(p)), value(AmplificationEndMoments(p, 1))}
		for j, v := range values {
			require(t, v > previous[j], p, v, previous[j])
		}
		previous = values
	}
	require(t, value(AmplificationEndMoments(T(0.05), -1)) == 1, "end maximum")
	for _, p := range []T{0.2, 0.6} {
		expected := 1 / cos(fromF64[T](math.Pi/2)*sqrt(p))
		require(t, abs(value(AmplificationEndMoments(p, 1))-expected) <= 16*epsilon[T]()*expected, p)
	}
}

// Given tiny and near-critical loads, when deflections run, then series limits and growth hold.
func TestDeflectionAmplificationFixedPointLoadDeflectionAmplificationFixedUniformLoadProperties(t *testing.T) {
	beamDeflectionProperties[float64](t)
	beamDeflectionProperties[float32](t)
}

func beamTiny[T Float]() []T {
	normal := fromF64[T](choose(is32[T](), 0x1p-126, 0x1p-1022))
	return []T{0, normal, normal * epsilon[T]()}
}

func beamDeflectionProperties[T Float](t *testing.T) {
	for i, fn := range []func(T) (T, error){DeflectionAmplificationUniformLoad[T], DeflectionAmplificationPointLoad[T], DeflectionAmplificationFixedUniformLoad[T], DeflectionAmplificationFixedPointLoad[T]} {
		for _, p := range beamTiny[T]() {
			require(t, value(fn(p)) == 1, i, p)
		}
		previous := T(1)
		limit := choose(i < 2, 1.0, 4.0)
		for _, p := range []float64{0.01, 0.405, 0.406, 0.5, 0.999} {
			v := value(fn(T(p * limit)))
			require(t, isFinite(v) && v > previous, i, p, v)
			previous = v
		}
		require(t, value(fn(T(limit)-2*epsilon[T]())) > previous, i)
		p := T(1e-4)
		z := fromF64[T](math.Pi/2) * fromF64[T](math.Pi/2) * p
		coefficient := T([]float64{61.0 / 150.0, 0.4, 0.1, 0.1}[i])
		require(t, abs(value(fn(p))-(1+T(coefficient*z))) <= T(z*z)+4*epsilon[T](), i)
	}
}

// Given loads across pinned Euler and toward fixed Euler, when fixed moments run, then growth stays regular.
func TestAmplificationFixedUniformEndAmplificationFixedUniformMidAmplificationFixedPointLoadProperties(t *testing.T) {
	beamFixedProperties[float64](t)
	beamFixedProperties[float32](t)
}

func beamFixedProperties[T Float](t *testing.T) {
	for _, fn := range []func(T) (T, error){AmplificationFixedUniformEnd[T], AmplificationFixedUniformMid[T], AmplificationFixedPointLoad[T]} {
		for _, p := range beamTiny[T]() {
			require(t, value(fn(p)) == 1, p)
		}
		previous := T(1)
		for _, p := range []float64{0.01, 0.405, 0.406, 0.5, 0.999, 1, 1.001, 2, 3.9999} {
			v := value(fn(T(p)))
			require(t, isFinite(v) && v > previous, p, v, previous)
			previous = v
		}
		require(t, value(fn(4-2*epsilon[T]())) > previous, previous)
	}
	p := T(1e-6)
	first := 1 + T(p*fromF64[T](math.Pi)*fromF64[T](math.Pi)/60)
	remainder := T(p*p/20) + 4*epsilon[T]()
	require(t, abs(value(AmplificationFixedUniformEnd(p))-first) <= remainder, first)
}

// Given invalid inputs, when called, then errors.As names the first Rust argument and reason.
func TestAmplificationUniformLoadInvalidInputsNameTheFirstArgument(t *testing.T) {
	beamInputs[float64](t)
	beamInputs[float32](t)
}

func beamInputError(t *testing.T, err error, name, reason string) {
	t.Helper()
	var input *InvalidInputError
	require(t, errors.As(err, &input), err)
	require(t, input.Name == name && input.Reason == reason, input, name, reason)
}

func beamInputs[T Float](t *testing.T) {
	for i, fn := range []func(T) (T, error){AmplificationUniformLoad[T], AmplificationPointLoad[T], DeflectionAmplificationUniformLoad[T], DeflectionAmplificationPointLoad[T], AmplificationFixedUniformEnd[T], AmplificationFixedUniformMid[T], AmplificationFixedPointLoad[T], DeflectionAmplificationFixedUniformLoad[T], DeflectionAmplificationFixedPointLoad[T]} {
		limit := T(choose(i < 4, 1, 4))
		for _, p := range []T{limit, limit + 1, -0.1, T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))} {
			reason := choose(p < 0, "must be finite and not negative", choose(i < 4, "must be less than 1", "must be less than 4"))
			reason = choose(isFinite(p), reason, "must be finite")
			beamInputError(t, errorOf(fn(p)), "p", reason)
			if i < 2 {
				for _, beta := range []T{1, T(math.NaN())} {
					beamInputError(t, errorOf(AmplificationEndMoments(p, beta)), "p", reason)
				}
			}
		}
	}
	for _, beta := range []T{1.5, -1.5, T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))} {
		reason := choose(isFinite(beta), "must be in [-1, 1]", "must be finite")
		beamInputError(t, errorOf(AmplificationEndMoments(T(0.5), beta)), "beta", reason)
	}
}
