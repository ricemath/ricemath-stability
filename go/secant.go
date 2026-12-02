package stability

import "math"

// SecantMaxStress returns sigma*(1+ecc/cos(u)), u=slenderness/2*sqrt(sigma/e),
// in the same stress units as sigma and e; slenderness and ecc are dimensionless.
// InvalidInputError names nonfinite inputs, sigma or ecc below zero, e or slenderness
// at or below zero, or sigma at or above Euler. Overflow gives NotFiniteError.
func SecantMaxStress[T Float](sigma, e, slenderness, ecc T) (T, error) {
	if err := checkNonnegative("sigma", sigma); err != nil {
		return 0, err
	}
	if err := positives([]string{"e", "slenderness"}, e, slenderness); err != nil {
		return 0, err
	}
	if err := checkNonnegative("ecc", ecc); err != nil {
		return 0, err
	}
	u := slenderness * T(0.5) * sqrt(sigma/e)
	c := cos(u)
	if u >= fromF64[T](math.Pi/2) || c <= 0 {
		return 0, &InvalidInputError{Name: "sigma", Reason: "must be less than the Euler stress"}
	}
	return finite(sigma * (1 + ecc/c))
}

// SecantYieldStress solves sigma*(1+ecc/cos(slenderness/2*sqrt(sigma/e)))=yieldStress
// below Euler, in the stress units of yieldStress and e. Slenderness and ecc are ratios.
// InvalidInputError names the first nonfinite or nonpositive input, including zero ecc.
// NotConvergedError marks a failed pole-free bisection; NotFiniteError marks overflow.
func SecantYieldStress[T Float](yieldStress, e, slenderness, ecc T) (T, error) {
	if err := positives([]string{"yield_stress", "e", "slenderness", "ecc"}, yieldStress, e, slenderness, ecc); err != nil {
		return 0, err
	}
	q := fromF64[T](math.Pi) / slenderness
	se := q * q * e
	hi := fmin(yieldStress, se)
	h := slenderness * T(0.5)
	g := func(s T) T { return T((s-yieldStress)*cos(h*sqrt(s/e))) + T(s*ecc) }
	if g(hi) <= 0 {
		return hi, nil
	}
	v, err := bisect(g, 0, hi)
	if err != nil {
		return 0, err
	}
	return finite(v)
}

// SecantMaxStressUnequal returns sigma*(1+eccB*amp) in the stress units of sigma
// and e, with dimensionless slenderness and end ratios |eccA|<=eccB. For an interior
// peak, amp=hypot((1+beta)*sin(u),(1-beta)*cos(u))/(2*sin(u)*cos(u)), beta=eccA/eccB;
// otherwise amp=1, where u=slenderness/2*sqrt(sigma/e). Equal ends use SecantMaxStress.
// InvalidInputError names nonfinite or out-of-range inputs: sigma>=0 below Euler,
// e and slenderness>0, eccB>=0, |eccA|<=eccB. Overflow gives NotFiniteError.
func SecantMaxStressUnequal[T Float](sigma, e, slenderness, eccA, eccB T) (T, error) {
	if err := checkNonnegative("sigma", sigma); err != nil {
		return 0, err
	}
	if err := positives([]string{"e", "slenderness"}, e, slenderness); err != nil {
		return 0, err
	}
	if err := checkSecantEnds(eccA, eccB); err != nil {
		return 0, err
	}
	if eccA == eccB {
		return SecantMaxStress(sigma, e, slenderness, eccB)
	}
	u := slenderness * T(0.5) * sqrt(sigma/e)
	c := cos(u)
	if u >= fromF64[T](math.Pi/2) || c <= 0 {
		return 0, &InvalidInputError{Name: "sigma", Reason: "must be less than the Euler stress"}
	}
	sn := sin(u)
	beta := eccA / eccB
	amp := T(1)
	if beta > T(c*c)-T(sn*sn) {
		amp = hypot((1+beta)*sn, (1-beta)*c) / (2 * sn * c)
	}
	return finite(sigma * (1 + T(eccB*amp)))
}

func checkSecantEnds[T Float](a, b T) error {
	if err := checkNonnegative("ecc_b", b); err != nil {
		return err
	}
	if err := checkFinite("ecc_a", a); err != nil {
		return err
	}
	if abs(a) > b {
		return &InvalidInputError{Name: "ecc_a", Reason: "absolute value must not exceed ecc_b"}
	}
	return nil
}

// SecantYieldStressUnequal solves SecantMaxStressUnequal(sigma,...)=yieldStress,
// bounded by min(yieldStress, Euler stress), in the stress units of yieldStress and e.
// Slenderness and end ratios are dimensionless. Zero or opposite ends return
// min(Euler stress,yieldStress/(1+eccB)); equal positive ends use SecantYieldStress.
// InvalidInputError names nonfinite inputs or yieldStress, e, slenderness<=0,
// eccB<0 or |eccA|>eccB. NotConvergedError marks failed pole-free bisection;
// NotFiniteError marks an unrepresentable result.
func SecantYieldStressUnequal[T Float](yieldStress, e, slenderness, eccA, eccB T) (T, error) {
	if err := positives([]string{"yield_stress", "e", "slenderness"}, yieldStress, e, slenderness); err != nil {
		return 0, err
	}
	if err := checkSecantEnds(eccA, eccB); err != nil {
		return 0, err
	}
	if eccA == eccB && eccB > 0 {
		return SecantYieldStress(yieldStress, e, slenderness, eccB)
	}
	q := fromF64[T](math.Pi) / slenderness
	hi := fmin(yieldStress, q*q*e)
	if eccB == 0 || eccA == -eccB {
		return finite(fmin(hi, yieldStress/(1+eccB)))
	}
	beta := eccA / eccB
	g := func(s T) T {
		u := slenderness * T(0.5) * sqrt(s/e)
		sn, c := sin(u), cos(u)
		if beta > T(c*c)-T(sn*sn) {
			return T((s-yieldStress)*(2*sn*c)) + T(s*eccB*hypot((1+beta)*sn, (1-beta)*c))
		}
		return (s - yieldStress) + T(s*eccB)
	}
	if g(hi) <= 0 {
		return finite(hi)
	}
	v, err := bisect(g, 0, hi)
	if err != nil {
		return 0, err
	}
	return finite(v)
}
