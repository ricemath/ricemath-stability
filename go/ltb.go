package stability

import "math"

func ltbInputs[T Float](e, g, iy, j, cw T) error {
	if err := positives([]string{"e", "g", "iy", "j"}, e, g, iy, j); err != nil {
		return err
	}
	return checkNonnegative("cw", cw)
}

// LtbMoment returns pi/(k*l)*sqrt(e*iy)*sqrt(g*j+(pi/(kw*l))^2*e*cw).
// Use consistent units: e and g are stresses, iy and j are length^4, cw is
// length^6, l is length, k and kw are dimensionless; the result is force*length.
// InvalidInputError names the first nonfinite or nonpositive input (cw may be
// zero). NotFiniteError reports a nonfinite result.
func LtbMoment[T Float](e, g, iy, j, cw, l, k, kw T) (T, error) {
	if err := ltbInputs(e, g, iy, j, cw); err != nil {
		return 0, err
	}
	if err := positives([]string{"l", "k", "kw"}, l, k, kw); err != nil {
		return 0, err
	}
	q := fromF64[T](math.Pi) / (k * l)
	qw := fromF64[T](math.Pi) / (kw * l)
	return finite(q * sqrt(e*iy) * sqrt(T(g*j)+T(qw*qw*e*cw)))
}

// LtbLength returns pi/m*sqrt(e*iy)*sqrt((g*j+hypot(g*j,2*m*sqrt(cw/iy)))/2),
// the length whose critical moment is m for k=kw=1. Use consistent units:
// e and g are stresses, iy and j are length^4, cw is length^6, m is force*length.
// InvalidInputError names the first nonfinite or nonpositive input (cw may be
// zero). NotFiniteError reports a nonfinite result.
func LtbLength[T Float](e, g, iy, j, cw, m T) (T, error) {
	if err := ltbInputs(e, g, iy, j, cw); err != nil {
		return 0, err
	}
	if err := checkPositive("m", m); err != nil {
		return 0, err
	}
	gj := g * j
	d := hypot(gj, 2*m*sqrt(cw/iy))
	return finite(fromF64[T](math.Pi) / m * sqrt(e*iy) * sqrt((gj+d)*T(0.5)))
}

// LtbMomentMonosymmetric returns py*(a+sqrt(a*a+c)), with py=(pi/l)^2*e*iy,
// a=betaX/2 and c=cw/iy+g*j/py; a negative a uses c/(sqrt(a*a+c)-a).
// Use consistent units: e and g are stresses, iy and j are length^4, cw is
// length^6, betaX and l are lengths; the result is force*length. Positive betaX
// places the larger flange in compression. InvalidInputError names the first
// nonfinite input or nonpositive e, g, iy, j or l, or negative cw.
// NotFiniteError reports a nonfinite result.
func LtbMomentMonosymmetric[T Float](e, g, iy, j, cw, betaX, l T) (T, error) {
	if err := ltbInputs(e, g, iy, j, cw); err != nil {
		return 0, err
	}
	if err := checkFinite("beta_x", betaX); err != nil {
		return 0, err
	}
	if err := checkPositive("l", l); err != nil {
		return 0, err
	}
	q := fromF64[T](math.Pi) / l
	py := q * q * e * iy
	a := betaX * T(0.5)
	c := cw/iy + T(g*j/py)
	root := sqrt(T(a*a) + c)
	factor := a + root
	if a < 0 {
		factor = c / (root - a)
	}
	return finite(py * factor)
}
