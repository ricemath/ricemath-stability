package stability

import "math"

// Abs, floor and correctly rounded sqrt match libm for both precisions.
// Hypot, sin, cos and tan use Go algorithms, computing float32 in float64 then
// rounding; they agree with Rust libm within the fixture tolerances.
func is32[T Float]() bool { return T(1+0x1p-30) == 1 }

func choose[T any](ok bool, a, b T) T {
	if ok {
		return a
	}
	return b
}

func epsilon[T Float]() T                         { return fromF64[T](choose(is32[T](), 0x1p-23, 0x1p-52)) }
func fromF64[T Float](v float64) T                { return T(v) }
func fmin[T Float](x, y T) T                      { return choose(x < y, x, y) }
func fmax[T Float](x, y T) T                      { return choose(x > y, x, y) }
func abs[T Float](x T) T                          { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T                         { return T(math.Sqrt(float64(x))) }
func hypot[T Float](x, y T) T                     { return T(math.Hypot(float64(x), float64(y))) }
func sin[T Float](x T) T                          { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T                          { return T(math.Cos(float64(x))) }
func tan[T Float](x T) T                          { return T(math.Tan(float64(x))) }
func floor[T Float](x T) T                        { return T(math.Floor(float64(x))) }
func isNaN[T Float](x T) bool                     { return math.IsNaN(float64(x)) }
func isFinite[T Float](x T) bool                  { return !isNaN(x) && !math.IsInf(float64(x), 0) }
func checkFinite[T Float](name string, v T) error { return checkDomain(name, v, true, "") }
func checkPositive[T Float](name string, v T) error {
	return checkDomain(name, v, v > 0, "must be finite and greater than 0")
}

func checkNonnegative[T Float](name string, v T) error {
	return checkDomain(name, v, v >= 0, "must be finite and not negative")
}

func checkDomain[T Float](name string, v T, ok bool, reason string) error {
	if !isFinite(v) {
		reason = "must be finite"
	} else if ok {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: reason}
}

func positives[T Float](names []string, values ...T) error {
	for j, name := range names {
		if err := checkPositive(name, values[j]); err != nil {
			return err
		}
	}
	return nil
}

func finite[T Float](v T) (T, error) {
	if !isFinite(v) {
		return 0, &NotFiniteError{}
	}
	return v, nil
}
