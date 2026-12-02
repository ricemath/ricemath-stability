package stability

import (
	"errors"
	"math"
	"testing"
)

func TestBisectFindsTheLastBit(t *testing.T) {
	r, e := bisect(func(x float64) float64 { return x*x - 2 }, 1, 2)
	near(t, must(t, r, e), math.Sqrt2, epsilon[float64]())
	s, f := bisect(func(x float32) float32 { return TProduct(x, x) - 2 }, 0, 2)
	near(t, must(t, s, f), float32(math.Sqrt2), epsilon[float32]())
	for _, root := range []float64{1, 2, 3} {
		r, e := bisect(func(x float64) float64 { return x - root }, 1, 3)
		near(t, must(t, r, e), root, 0)
	}
	r, e = bisect(func(x float64) float64 { return x - 1e-300 }, 0, 1)
	near(t, must(t, r, e), 1e-300, 1e-315)
}
func TProduct[T Float](x, y T) T { return T(x * y) }
func TestBisectNoBracketAndNaNAreErrors(t *testing.T) {
	for _, fn := range []func(float64) float64{func(x float64) float64 { return TProduct(x, x) + 1 }, func(x float64) float64 { return 1 - x }, func(x float64) float64 {
		if x > 0.7 {
			return math.NaN()
		}
		return x - 0.9
	}} {
		_, e := bisect(fn, 0, 2)
		var n *NotConvergedError
		if !errors.As(e, &n) || n.Steps != 0 {
			t.Fatal(e)
		}
	}
	_, e := bisect(func(x float64) float64 {
		if x == 0.5 {
			return math.NaN()
		}
		return x - 0.7
	}, 0, 1)
	if !errors.Is(e, ErrNotConverged) {
		t.Fatal(e)
	}
	_, e = bisect(func(x float64) float64 { return x - 0.5 }, math.NaN(), 1)
	if !errors.Is(e, ErrNotConverged) {
		t.Fatal(e)
	}
}
