package stability

import "math"

// KBraced returns the dimensionless effective length K in (1/2, 1) for a braced
// column. With x = pi/K it solves (ga*gb/4)*x² + ((ga+gb)/2)*(1-x/tan(x))
// + 2*tan(x/2)/x - 1 = 0 in pole-free form. The dimensionless end ratios ga,
// then gb must be finite and positive, otherwise InvalidInputError names them.
// A failed root search returns NotConvergedError; nonfinite K returns NotFiniteError.
func KBraced[T Float](ga, gb T) (T, error) {
	if err := positives([]string{"ga", "gb"}, ga, gb); err != nil {
		return 0, err
	}
	a := ga * gb * 0.25
	b := (ga + gb) * 0.5
	pi := T(math.Pi)
	x, err := bisect(func(x T) T {
		s, c := sin(x), cos(x)
		xs := x * s
		return -(T(a*x*x*xs) + T(b*(xs-T(x*x*c))) + T(2*(1-c)) - xs)
	}, pi, 2*pi)
	if err != nil {
		return 0, err
	}
	return finite(pi / x)
}

// KSway returns the dimensionless effective length K > 1 for a sway column.
// With x = pi/K it solves (ga*gb*x²-36)/(6*(ga+gb)) - x/tan(x) = 0
// in pole-free form. Dimensionless ga, then gb must be finite and positive,
// otherwise InvalidInputError names them. A failed search returns
// NotConvergedError; nonfinite K returns NotFiniteError.
func KSway[T Float](ga, gb T) (T, error) {
	if err := positives([]string{"ga", "gb"}, ga, gb); err != nil {
		return 0, err
	}
	sum, prod := ga+gb, ga*gb
	pi := T(math.Pi)
	x, err := bisect(func(x T) T {
		sc := T(1)
		if x > 0 {
			sc = sin(x) / x
		}
		return T((T(prod*x*x)-36)*sc) - T(6*sum*cos(x))
	}, T(0), pi)
	if err != nil {
		return 0, err
	}
	return finite(pi / x)
}

// GForKBraced returns the dimensionless end restraint ga for a braced target K.
// For x = pi/k and ct = x*cos(x)/sin(x), ga is
// (1-2*tan(x/2)/x-(gb/2)*(1-ct))/((gb/4)*x²+(1-ct)/2).
// InvalidInputError checks finite positive gb first, then finite k in (1/2, 1).
// An unattainable target (nonfinite or nonpositive ga) names k as invalid.
func GForKBraced[T Float](k, gb T) (T, error) {
	if err := checkPositive("gb", gb); err != nil {
		return 0, err
	}
	if !(isFinite(k) && k > 0.5 && k < 1) {
		return 0, &InvalidInputError{Name: "k", Reason: "must be finite and in (1/2, 1)"}
	}
	x := T(math.Pi) / k
	ct := x * cos(x) / sin(x)
	oneCT := 1 - ct
	num := 1 - 2*tan(x*0.5)/x - T(gb*0.5*oneCT)
	den := T(gb*0.25*x*x) + T(0.5*oneCT)
	return positiveRestraint(num / den)
}

// GForKSway returns the dimensionless end restraint ga for a sway target K.
// For x = pi/k and ct = x*cos(x)/sin(x), ga = (36+6*gb*ct)/(gb*x²-6*ct).
// InvalidInputError checks finite positive gb first, then finite k > 1.
// An unattainable target (nonfinite or nonpositive ga) names k as invalid.
func GForKSway[T Float](k, gb T) (T, error) {
	if err := checkPositive("gb", gb); err != nil {
		return 0, err
	}
	if !(isFinite(k) && k > 1) {
		return 0, &InvalidInputError{Name: "k", Reason: "must be finite and greater than 1"}
	}
	x := T(math.Pi) / k
	ct := x * cos(x) / sin(x)
	ga := (36 + T(6*gb*ct)) / (T(gb*x*x) - T(6*ct))
	return positiveRestraint(ga)
}

func positiveRestraint[T Float](ga T) (T, error) {
	if isFinite(ga) && ga > 0 {
		return ga, nil
	}
	return 0, &InvalidInputError{Name: "k", Reason: "no positive end restraint gives this K"}
}

// alignmentSeries evaluates sin(v)-v*cos(v) when isF, or v-sin(v) otherwise,
// for |v| <= 1, avoiding cancellation at small arguments.
func alignmentSeries[T Float](v T, isF bool) T {
	v2 := v * v
	term := v * v2 / 6
	sum, sign := T(0), T(1)
	for k := uint32(1); k <= 14; k++ {
		weight := T(1)
		if isF {
			weight = T(2 * k)
		}
		sum += T(sign * weight * term)
		term = term * v2 / (T(2*k+2) * T(2*k+3))
		sign = -sign
	}
	return sum
}

func alignmentF[T Float](v T) T {
	if abs(v) <= 1 {
		return alignmentSeries(v, true)
	}
	return sin(v) - T(v*cos(v))
}

func alignmentG[T Float](v T) T {
	if abs(v) <= 1 {
		return alignmentSeries(v, false)
	}
	return v - sin(v)
}

// Functions returns the dimensionless stability functions [s, s*c] for the
// dimensionless load ratio p = P/P_euler. With w = pi*sqrt(p), f(v) = sin(v)
// - v*cos(v), g(w) = w-sin(w), and d = 4*sin(w/2)*f(w/2), these are
// [w*f(w)/d, w*g(w)/d]. At p = 0 it returns [4, 2]. Series avoid cancellation
// for arguments of magnitude <= 1. InvalidInputError names p unless finite
// and in [0, 4); a nonfinite component returns NotFiniteError.
func Functions[T Float](p T) ([2]T, error) {
	if !(isFinite(p) && p >= 0 && p < 4) {
		return [2]T{}, &InvalidInputError{Name: "p", Reason: "must be finite and in [0, 4)"}
	}
	if p == 0 {
		return [2]T{4, 2}, nil
	}
	w := T(math.Pi) * sqrt(p)
	h := w * 0.5
	den := 4 * sin(h) * alignmentF(h)
	s, err := finite(w * alignmentF(w) / den)
	if err != nil {
		return [2]T{}, err
	}
	sc, err := finite(w * alignmentG(w) / den)
	if err != nil {
		return [2]T{}, err
	}
	return [2]T{s, sc}, nil
}
