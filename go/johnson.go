package stability

import "math"

// JohnsonTransition returns the dimensionless slenderness pi*sqrt(2*e)/sqrt(yieldStress).
// The moduli and yield stress use the same stress units. InvalidInputError names
// the first nonfinite or nonpositive input; NotFiniteError reports overflow.
func JohnsonTransition[T Float](yieldStress, e T) (T, error) {
	if err := positives([]string{"yield_stress", "e"}, yieldStress, e); err != nil {
		return 0, err
	}
	return finite(fromF64[T](math.Pi*math.Sqrt2) * (sqrt(e) / sqrt(yieldStress)))
}

// JohnsonStress returns yieldStress*(1-(slenderness/transition)^2/2) up to the
// transition, then pi^2*e/slenderness^2, in the stress units of yieldStress and e.
// Slenderness is dimensionless. InvalidInputError names the first nonfinite input,
// nonpositive stress or modulus, or negative slenderness. NotFiniteError reports
// overflow of the transition (checked before branching) or result.
func JohnsonStress[T Float](yieldStress, e, slenderness T) (T, error) {
	if err := positives([]string{"yield_stress", "e"}, yieldStress, e); err != nil {
		return 0, err
	}
	if err := checkNonnegative("slenderness", slenderness); err != nil {
		return 0, err
	}
	lt, err := finite(fromF64[T](math.Pi*math.Sqrt2) * (sqrt(e) / sqrt(yieldStress)))
	if err != nil {
		return 0, err
	}
	if slenderness <= lt {
		t := slenderness / lt
		return finite(yieldStress * (1 - T(T(0.5)*t*t)))
	}
	q := fromF64[T](math.Pi) / slenderness
	return finite(q * q * e)
}

// RankineStress returns yieldStress/(1+yieldStress/e*(slenderness/pi)^2), in
// the stress units of yieldStress and e; slenderness is dimensionless.
// InvalidInputError names the first nonfinite input, nonpositive stress or
// modulus, or negative slenderness. NotFiniteError reports a nonfinite result.
func RankineStress[T Float](yieldStress, e, slenderness T) (T, error) {
	if err := positives([]string{"yield_stress", "e"}, yieldStress, e); err != nil {
		return 0, err
	}
	if err := checkNonnegative("slenderness", slenderness); err != nil {
		return 0, err
	}
	q := slenderness / fromF64[T](math.Pi)
	return finite(yieldStress / (1 + T(yieldStress/e*q*q)))
}

func curveInputs[T Float](e, sigma02, n T) error {
	if err := positives([]string{"e", "sigma_02"}, e, sigma02); err != nil {
		return err
	}
	if err := checkFinite("n", n); err != nil {
		return err
	}
	if n <= 1 {
		return &InvalidInputError{Name: "n", Reason: "must be finite and greater than 1"}
	}
	return nil
}

func curvePower[T Float](base, exponent T) T { return T(math.Pow(float64(base), float64(exponent))) }

// TangentModulus returns e/(1+0.002*n*(e/sigma02)*(sigma/sigma02)^(n-1))
// for a Ramberg-Osgood curve; at sigma=0 it returns e. All stresses and the
// result use the same units; n is dimensionless. InvalidInputError names the
// first nonfinite input, nonpositive e or sigma02, n<=1, or negative sigma.
// NotFiniteError reports a nonfinite denominator or result.
func TangentModulus[T Float](e, sigma02, n, sigma T) (T, error) {
	if err := curveInputs(e, sigma02, n); err != nil {
		return 0, err
	}
	if err := checkNonnegative("sigma", sigma); err != nil {
		return 0, err
	}
	if sigma == 0 {
		return e, nil
	}
	a := fromF64[T](0.002) * n
	denominator, err := finite(1 + T(a*(e/sigma02)*curvePower(sigma/sigma02, n-1)))
	if err != nil {
		return 0, err
	}
	return finite(e / denominator)
}

// TangentModulusStress solves sigma=pi^2*TangentModulus(sigma)/slenderness^2
// in the stress units of e and sigma02; n and slenderness are dimensionless.
// InvalidInputError names the first nonfinite input, nonpositive e, sigma02 or
// slenderness, or n<=1. NotFiniteError reports a nonfinite target or upper bound;
// NotConvergedError reports a failed bisection.
func TangentModulusStress[T Float](e, sigma02, n, slenderness T) (T, error) {
	if err := curveInputs(e, sigma02, n); err != nil {
		return 0, err
	}
	if err := checkPositive("slenderness", slenderness); err != nil {
		return 0, err
	}
	a := fromF64[T](0.002) * n
	q := fromF64[T](math.Pi) / slenderness
	target, err := finite(q * q)
	if err != nil {
		return 0, err
	}
	hi, err := finite(fmin(target*e, sigma02*curvePower(target/a, 1/n)))
	if err != nil {
		return 0, err
	}
	return bisect(func(sigma T) T { return sigma/e + T(a*curvePower(sigma/sigma02, n)) - target }, 0, hi)
}
