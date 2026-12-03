package stability

import "math"

// TorsionalLoad returns (g*j+(pi/lz)^2*e*cw)/r0^2, a force.
// Use consistent units: e and g are stresses, j is length^4, cw is length^6,
// and lz and r0 are lengths. InvalidInputError names the first nonfinite or
// nonpositive input (cw may be zero); NotFiniteError reports overflow.
func TorsionalLoad[T Float](e, g, j, cw, lz, r0 T) (T, error) {
	if err := positives([]string{"e", "g", "j"}, e, g, j); err != nil {
		return 0, err
	}
	if err := checkNonnegative("cw", cw); err != nil {
		return 0, err
	}
	if err := positives([]string{"l_z", "r0"}, lz, r0); err != nil {
		return 0, err
	}
	q := fromF64[T](math.Pi) / lz
	return finite((T(g*j) + T(q*q*e*cw)) / r0 / r0)
}

// FlexuralTorsionalSymmetric returns 2*py*pz/(py+pz+d), where
// d=hypot(py-pz,2*sqrt(1-h)*sqrt(py)*sqrt(pz)). Loads and result use force
// units; h is dimensionless. InvalidInputError names the first nonfinite or
// nonpositive input, or h>1. NotFiniteError reports a nonfinite result.
func FlexuralTorsionalSymmetric[T Float](py, pz, h T) (T, error) {
	if err := positives([]string{"py", "pz", "h"}, py, pz, h); err != nil {
		return 0, err
	}
	if h > 1 {
		return 0, &InvalidInputError{Name: "h", Reason: "must be at most 1"}
	}
	d := hypot(py-pz, 2*sqrt(1-h)*sqrt(py)*sqrt(pz))
	w := (py + pz) + d
	return finite(2 * (py / w) * pz)
}

// FlexuralTorsionalLoad returns the lowest root of
// (p-px)*(p-py)*(p-pz)-p^2*((x0/r0)^2*(p-py)+(y0/r0)^2*(p-px))=0.
// Loads and result use force units; offsets x0, y0 and radius r0 use length.
// InvalidInputError names the first invalid input: loads and r0 must be finite
// and positive, offsets finite, and r0^2>x0^2+y0^2. NotConvergedError reports
// root failure; NotFiniteError reports a nonfinite result.
func FlexuralTorsionalLoad[T Float](px, py, pz, x0, y0, r0 T) (T, error) {
	if err := positives([]string{"px", "py", "pz"}, px, py, pz); err != nil {
		return 0, err
	}
	if err := checkFinite("x0", x0); err != nil {
		return 0, err
	}
	if err := checkFinite("y0", y0); err != nil {
		return 0, err
	}
	if err := checkPositive("r0", r0); err != nil {
		return 0, err
	}
	m := fmin(fmin(px, py), pz)
	xr, yr, zr := px/m, py/m, pz/m
	a, b := (x0/r0)*(x0/r0), (y0/r0)*(y0/r0)
	if a+b >= 1 {
		return 0, &InvalidInputError{Name: "r0", Reason: "must satisfy r0^2 > x0^2 + y0^2"}
	}
	root, err := bisect(func(t T) T {
		return T((t-xr)*(t-yr)*(t-zr)) - T(t*t*(T(a*(t-yr))+T(b*(t-xr))))
	}, T(0), T(1))
	if err != nil {
		return 0, err
	}
	return finite(root * m)
}
