package stability

import (
	"errors"
	"math"
	"testing"
)

func TestBisectFindsTheLastBit(t *testing.T) {
	near(t, value(bisect(func(x float64) float64 { return x*x - 2 }, 1, 2)), math.Sqrt2, epsilon[float64]())
	near(t, value(bisect(func(x float32) float32 { return float32(x*x) - 2 }, 0, 2)), float32(math.Sqrt2), epsilon[float32]())
	for _, root := range []float64{1, 2, 3} {
		near(t, value(bisect(func(x float64) float64 { return x - root }, 1, 3)), root, 0)
	}
	near(t, value(bisect(func(x float64) float64 { return x - 1e-300 }, 0, 1)), 1e-300, 1e-315)
}
func product[T Float](x, y T) T { return T(x * y) }
func TestBisectNoBracketAndNaNAreErrors(t *testing.T) {
	for _, fn := range []func(float64) float64{func(x float64) float64 { return product(x, x) + 1 }, func(x float64) float64 { return 1 - x }, func(x float64) float64 {
		if x > 0.7 {
			return math.NaN()
		}
		return x - 0.9
	}} {
		_, e := bisect(fn, 0, 2)
		var n *NotConvergedError
		require(t, errors.As(e, &n) && n.Steps == 0, e)
	}
	_, e := bisect(func(x float64) float64 {
		if x == 0.5 {
			return math.NaN()
		}
		return x - 0.7
	}, 0, 1)
	require(t, errors.Is(e, ErrNotConverged), e)
	_, e = bisect(func(x float64) float64 { return x - 0.5 }, math.NaN(), 1)
	require(t, errors.Is(e, ErrNotConverged), e)
}

func TestFloatHelpers(t *testing.T) {
	type named float32
	require(t, checkFinite("x", 1.0) == nil && errorMatches("InvalidInput:x", checkFinite("x", math.NaN())), "finite checks")
	require(t, is32[named]() && !is32[float64](), "precision")
	near(t, hypot(float32(3), 4), float32(5), 0)
	near(t, tan(0.0), 0.0, 0)
	require(t, fmin(math.NaN(), 2) == 2 && fmax(math.NaN(), 2) == 2 && isNaN(fmin(2, math.NaN())) && isNaN(fmax(2, math.NaN())), "NaN selection")
	require(t, math.Signbit(fmin(0.0, math.Copysign(0, -1))) && !math.Signbit(abs(math.Copysign(0, -1))), "zero sign")
}
