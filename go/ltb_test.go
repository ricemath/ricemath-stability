package stability

import (
	"math"
	"testing"
)

// Given generated rows, when both types replay, then O/X values and input errors agree.
func TestLtbMomentLtbLengthLtbMomentMonosymmetricReplay(t *testing.T) {
	ltbReplay[float64](t)
	ltbReplay[float32](t)
}

func ltbReplay[T Float](t *testing.T) {
	for _, tc := range []struct {
		group, name  string
		fn           func([]T) (T, error)
		rows, errors int
	}{
		{"cases", "ltb_moment", func(a []T) (T, error) { return LtbMoment(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]) }, 68, 4},
		{"cases", "ltb_length", func(a []T) (T, error) { return LtbLength(a[0], a[1], a[2], a[3], a[4], a[5]) }, 22, 2},
		{"ltb_mono", "ltb_moment_monosymmetric", func(a []T) (T, error) { return LtbMomentMonosymmetric(a[0], a[1], a[2], a[3], a[4], a[5], a[6]) }, 141, 33},
	} {
		r := replay(t, tc.group, tc.name, "-", func(a []T) ([]T, error) { v, err := tc.fn(a); return []T{v}, err })
		t.Logf("%s float32=%v: %+v", tc.name, is32[T](), r)
		require(t, r.Rows == tc.rows, tc.name, r)
		require(t, r.ErrorRows == tc.errors, tc.name, r)
	}
}

// Given spans, when moments are inverted, then length returns and moment falls with span.
func TestLtbLengthInvertsMomentAndLtbMomentFallsWithSpan(t *testing.T) {
	previous := math.Inf(1)
	for _, l := range []float64{100, 1000, 3000, 10000} {
		m := value(LtbMoment(2e5, 8e4, 1e6, 1e4, 1e10, l, 1, 1))
		near(t, value(LtbLength(2e5, 8e4, 1e6, 1e4, 1e10, m)), l, 1e-12*l)
		require(t, m < previous, l, m)
		previous = m
	}
}

// Given zero warping, when moment runs, then it equals the torsional limit.
func TestLtbMomentZeroWarpingHasTheTorsionalLimit(t *testing.T) {
	for _, l := range []float64{100, 1000, 3000, 10000} {
		m := value(LtbMoment(2e5, 8e4, 1e6, 1e4, 0, l, 1, 1))
		want := math.Pi / l * math.Sqrt(2e5*1e6*8e4*1e4)
		near(t, m, want, 8*epsilon[float64]()*want)
	}
}

// Given equal effective factors, when applied, then shortening the span gives identical bits.
func TestLtbMomentEffectiveFactorsScaleTheSpan(t *testing.T) {
	factored := value(LtbMoment(2e5, 8e4, 1e6, 1e4, 1e10, 3000.0, 0.5, 0.5))
	shorter := value(LtbMoment(2e5, 8e4, 1e6, 1e4, 1e10, 1500.0, 1, 1))
	require(t, math.Float64bits(factored) == math.Float64bits(shorter), factored, shorter)
}

// Given flange offsets, when their signs swap, then the product identity and symmetric limit hold.
func TestLtbMomentMonosymmetricRoutePProperties(t *testing.T) {
	for _, l := range []float64{100, 1000, 3000} {
		at := func(b float64) float64 { return value(LtbMomentMonosymmetric(2e5, 8e4, 1e6, 1e4, 1e10, b, l)) }
		zero := at(0)
		plain := value(LtbMoment(2e5, 8e4, 1e6, 1e4, 1e10, l, 1, 1))
		near(t, zero, plain, 16*epsilon[float64]()*plain)
		p := math.Pi * math.Pi * 2e5 * 1e6 / (l * l)
		c := 1e10/1e6 + 8e4*1e4/p
		for _, b := range []float64{0.01, 0.1, 1} {
			plus, minus := at(b), at(-b)
			require(t, plus > zero, b, plus, zero)
			near(t, plus*minus, p*p*c, 512*epsilon[float64]()*math.Abs(plus*minus))
		}
	}
}

// Given invalid inputs, when called, then the first invalid argument is named.
func TestLtbMomentLtbLengthLtbMomentMonosymmetricInvalidInputsNameTheArgument(t *testing.T) {
	for _, tc := range []struct {
		err  error
		name string
	}{
		{errorOf(LtbMoment(2e5, 8e4, 1e6, 0.0, 0, 3000, 1, 1)), "j"},
		{errorOf(LtbMoment(2e5, 8e4, 1e6, 1e4, -1.0, 3000, 1, 1)), "cw"},
		{errorOf(LtbMoment(2e5, 8e4, 1e6, 1e4, 0, 3000.0, 1, 0)), "kw"},
		{errorOf(LtbMoment(2e5, 8e4, 1e6, 1e4, 0, math.NaN(), 1, 1)), "l"},
		{errorOf(LtbLength(2e5, 8e4, 1e6, 1e4, 0, 0.0)), "m"},
		{errorOf(LtbLength(2e5, 8e4, -1.0, 1e4, 0, 1e6)), "iy"},
	} {
		require(t, errorMatches("InvalidInput:"+tc.name, tc.err), tc.name, tc.err)
	}
}
