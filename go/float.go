package stability

import "math"

// Abs and floor are exact; sqrt is correctly rounded for float64. For float32,
// sqrt rounds the float64 result again and can differ from libm sqrtf on a tie.
// Hypot, sin, cos and tan use Go algorithms rather than Rust libm; float32 calls
// compute in float64 then round. Fixture tolerances cover these differences.
func is32[T Float]() bool { return T(1+0x1p-30) == 1 }

func epsilon[T Float]() T {
	if is32[T]() {
		return fromF64[T](0x1p-23)
	}
	return fromF64[T](0x1p-52)
}
func fromF64[T Float](v float64) T { return T(v) }
func fmin[T Float](x, y T) T {
	if x < y {
		return x
	}
	return y
}

func fmax[T Float](x, y T) T {
	if x > y {
		return x
	}
	return y
}
func abs[T Float](x T) T         { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T        { return T(math.Sqrt(float64(x))) }
func hypot[T Float](x, y T) T    { return T(math.Hypot(float64(x), float64(y))) }
func sin[T Float](x T) T         { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T         { return T(math.Cos(float64(x))) }
func tan[T Float](x T) T         { return T(math.Tan(float64(x))) }
func floor[T Float](x T) T       { return T(math.Floor(float64(x))) }
func isNaN[T Float](x T) bool    { return math.IsNaN(float64(x)) }
func isFinite[T Float](x T) bool { return !isNaN(x) && !math.IsInf(float64(x), 0) }
func checkFinite[T Float](name string, v T) error {
	if !isFinite(v) {
		return &InvalidInputError{Name: name, Reason: "must be finite"}
	}
	return nil
}

func checkPositive[T Float](name string, v T) error {
	return checkDomain(name, v, v > 0, "must be finite and greater than 0")
}

func checkNonnegative[T Float](name string, v T) error {
	return checkDomain(name, v, v >= 0, "must be finite and not negative")
}

func checkDomain[T Float](name string, v T, ok bool, reason string) error {
	if err := checkFinite(name, v); err != nil {
		return err
	}
	if !ok {
		return &InvalidInputError{Name: name, Reason: reason}
	}
	return nil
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
