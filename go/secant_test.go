package stability

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-stability-rust/go/internal/fixture"
)

// Given the generated reference rows, when both precisions run, then O/X and input errors agree.
func TestSecantMaxStressAndSecantYieldStressReplay(t *testing.T) {
	secantReplay[float64](t)
	secantReplay[float32](t)
}

func secantReplay[T Float](t *testing.T) {
	for _, tc := range []struct {
		name         string
		fn           func(T, T, T, T) (T, error)
		rows, errors int
	}{
		{"secant_max_stress", SecantMaxStress[T], 101, 5},
		{"secant_yield_stress", SecantYieldStress[T], 64, 4},
	} {
		r := replay(t, "cases", tc.name, "-", func(a []T) ([]T, error) {
			v, err := tc.fn(a[0], a[1], a[2], a[3])
			return []T{v}, err
		})
		require(t, r.Rows == tc.rows && r.ErrorRows == tc.errors, r)
	}
}

func TestSecantMaxStressUnequalAndSecantYieldStressUnequalReplay(t *testing.T) {
	unequalReplay[float64](t)
	unequalReplay[float32](t)
}

// The unequal fixture permits scale=0 for exact-zero results; read it without the positive-scale helper.
func unequalReplay[T Float](t *testing.T) {
	table, err := fixture.Read("../tests/data/secant_unequal" + choose(is32[T](), "_f32.tsv", ".tsv"))
	require(t, err == nil, err)
	require(t, strings.Join(table.Columns, " ") == "function method case args index error o scale k x", table.Columns)
	reports := map[string]*replayReport{
		"secant_max_stress_unequal": {}, "secant_yield_stress_unequal": {},
	}
	failures := []string{}
	for _, c := range table.Rows {
		r, ok := reports[c[0]]
		require(t, ok && c[1] == "-" && c[4] == "0", c)
		raw, err := fixture.Floats(c[3], ",")
		require(t, err == nil && len(raw) == 5, c, err)
		a := make([]T, 5)
		for j, v := range raw {
			a[j] = T(v)
		}
		fn := SecantMaxStressUnequal[T]
		if c[0] == "secant_yield_stress_unequal" {
			fn = SecantYieldStressUnequal[T]
		}
		v, err := fn(a[0], a[1], a[2], a[3], a[4])
		r.Rows++
		if c[5] != "-" {
			r.ErrorRows++
			require(t, errorMatches(c[5], err), c, err)
			continue
		}
		require(t, err == nil, c, err)
		o, scale, k := number(t, c[6]), number(t, c[7]), number(t, c[8])
		require(t, isFinite(o) && scale == math.Abs(o) && k >= 16, c)
		if scale == 0 {
			require(t, v == 0 && number(t, c[9]) == 0, c, v)
			r.XRows++
		} else {
			checkValues(t, "secant_unequal", c, v, fmt.Sprint(c[:3]), r, &failures)
		}
	}
	require(t, len(failures) == 0, failures)
	total, errorRows := 0, 0
	for name, r := range reports {
		t.Logf("secant_unequal %s float32=%v: %+v", name, is32[T](), r)
		total += r.Rows
		errorRows += r.ErrorRows
	}
	require(t, total == 258 && errorRows >= 5, total, errorRows)
	require(t, reports["secant_max_stress_unequal"].Rows >= 180 && reports["secant_yield_stress_unequal"].Rows >= 45, reports)
}

func TestSecantYieldStressInverseGivesTheYieldStressBack(t *testing.T) {
	for _, lam := range []float64{10, 60, 88, 150} {
		for _, ecc := range []float64{0.01, 0.2, 1.5} {
			s := value(SecantYieldStress(250.0, 2e5, lam, ecc))
			near(t, value(SecantMaxStress(s, 2e5, lam, ecc)), 250, 1e-9*250)
			require(t, s < value(EulerStress(2e5, lam)) && s < 250, lam, ecc, s)
		}
	}
}

func TestSecantMaxStressRisesWithLoadAndEccentricity(t *testing.T) {
	at := func(s, ecc float64) float64 { return value(SecantMaxStress(s, 2e5, 120, ecc)) }
	require(t, at(50, 0.1) < at(60, 0.1) && at(50, 0.1) < at(50, 0.2), "monotonicity")
	near(t, at(1e-6, 0.3), 1.3e-6, 1e-14)
}

func TestSecantMaxStressUnequalAndSecantYieldStressUnequalRouteP(t *testing.T) {
	unequalProperties[float64](t)
	unequalProperties[float32](t)
}

func unequalProperties[T Float](t *testing.T) {
	e := T(200000)
	for _, length := range []T{20, 80, 200} {
		sigma := value(EulerStress(e, length)) * T(0.3)
		for _, b := range []T{1e-6, 0.3, 2} {
			require(t, value(SecantMaxStressUnequal(sigma, e, length, b, b)) == value(SecantMaxStress(sigma, e, length, b)), "equal forward ends")
			require(t, value(SecantYieldStressUnequal(T(250), e, length, b, b)) == value(SecantYieldStress(T(250), e, length, b)), "equal inverse ends")
			previous := T(0)
			for _, beta := range []T{-1, -0.5, 0, 0.5, 1} {
				a := beta * b
				stress := value(SecantMaxStressUnequal(sigma, e, length, a, b))
				require(t, stress >= previous, length, beta, stress, previous)
				previous = stress
				back := value(SecantYieldStressUnequal(stress, e, length, a, b))
				near(t, back, sigma, 32*epsilon[T]()*sigma)
			}
		}
		require(t, value(SecantMaxStressUnequal(sigma, e, length, 0, 0)) == sigma, "zero forward ends")
		require(t, value(SecantYieldStressUnequal(sigma, e, length, 0, 0)) == sigma, "zero inverse ends")
	}
}

func TestSecantYieldStressIsBelowBothLimits(t *testing.T) {
	s := value(SecantYieldStress(250.0, 200000, 316, 0.1))
	require(t, s > 0 && s < 19.8, s)
	f := value(SecantYieldStress(float32(250), 200000, 20, 0.1))
	require(t, f > 200 && f < 250, f)
}

// Given invalid arguments, when evaluated, then errors.As exposes the Rust input name and reason in order.
func TestSecantMaxStressAndSecantYieldStressInputsAreChecked(t *testing.T) {
	secantInputs[float64](t)
	secantInputs[float32](t)
}

func secantInputs[T Float](t *testing.T) {
	for _, inverse := range []bool{false, true} {
		fn := SecantMaxStress[T]
		names := []string{"sigma", "e", "slenderness", "ecc"}
		if inverse {
			fn = SecantYieldStress[T]
			names[0] = "yield_stress"
		}
		for j, name := range names {
			bads := []T{-1, T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))}
			if inverse || j == 1 || j == 2 {
				bads = append(bads, 0)
			}
			for _, bad := range bads {
				a := []T{1, 1, 1, 0.1}
				a[j] = bad
				var input *InvalidInputError
				err := errorOf(fn(a[0], a[1], a[2], a[3]))
				require(t, errors.As(err, &input) && input.Name == name, name, bad, err)
				want := "must be finite"
				if isFinite(bad) {
					want = choose(inverse || j == 1 || j == 2, "must be finite and greater than 0", "must be finite and not negative")
				}
				require(t, input.Reason == want, input)
			}
		}
		var input *InvalidInputError
		err := errorOf(fn(T(-1), T(0), T(0), T(-1)))
		require(t, errors.As(err, &input) && input.Name == names[0], err)
	}
	var input *InvalidInputError
	err := errorOf(SecantMaxStress(T(1), T(1), T(4), T(0.1)))
	require(t, errors.As(err, &input) && input.Name == "sigma" && input.Reason == "must be less than the Euler stress", err)
}

func TestSecantMaxStressUnequalAndSecantYieldStressUnequalInputs(t *testing.T) {
	for _, fn := range []func(float64, float64, float64, float64, float64) (float64, error){SecantMaxStressUnequal[float64], SecantYieldStressUnequal[float64]} {
		for _, tc := range []struct {
			a, b         float64
			name, reason string
		}{
			{math.NaN(), -1, "ecc_b", "must be finite and not negative"},
			{0, math.Inf(1), "ecc_b", "must be finite"},
			{math.NaN(), 1, "ecc_a", "must be finite"},
			{-2, 1, "ecc_a", "absolute value must not exceed ecc_b"},
		} {
			var input *InvalidInputError
			err := errorOf(fn(1, 1, 1, tc.a, tc.b))
			require(t, errors.As(err, &input) && input.Name == tc.name && input.Reason == tc.reason, err, tc)
		}
	}
}
