package stability

import "math"

// AmplificationUniformLoad returns the dimensionless pinned uniform-load moment
// ratio (sin(u/2)/(u/2))^2/cos(u), u=(pi/2)*sqrt(p), with limit 1 at zero.
// InvalidInputError names p unless finite in [0,1); overflow gives NotFiniteError.
func AmplificationUniformLoad[T Float](p T) (T, error) {
	if err := checkBeamP(p, false); err != nil {
		return 0, err
	}
	u := fromF64[T](math.Pi/2) * sqrt(p)
	h := u * T(0.5)
	s := T(1)
	if h > 0 {
		s = sin(h) / h
	}
	return finite(s * s / cos(u))
}

// AmplificationPointLoad returns the dimensionless pinned central-point-load
// moment ratio tan(u)/u, u=(pi/2)*sqrt(p), with limit 1 at zero.
// InvalidInputError names p unless finite in [0,1); overflow gives NotFiniteError.
func AmplificationPointLoad[T Float](p T) (T, error) {
	if err := checkBeamP(p, false); err != nil {
		return 0, err
	}
	u := fromF64[T](math.Pi/2) * sqrt(p)
	if u > 0 {
		return finite(tan(u) / u)
	}
	return finite(T(1))
}

// AmplificationEndMoments returns the dimensionless maximum moment ratio for
// MA=beta*MB, u=(pi/2)*sqrt(p): sqrt((1-beta)^2+4*beta*sin(u)^2)/(2*sin(u)*cos(u))
// when beta>cos(2*u), otherwise 1. InvalidInputError names p unless finite in
// [0,1), then beta unless finite in [-1,1]; overflow gives NotFiniteError.
func AmplificationEndMoments[T Float](p, beta T) (T, error) {
	if err := checkBeamP(p, false); err != nil {
		return 0, err
	}
	if err := checkFinite("beta", beta); err != nil {
		return 0, err
	}
	if beta < -1 || beta > 1 {
		return 0, &InvalidInputError{Name: "beta", Reason: "must be in [-1, 1]"}
	}
	u := fromF64[T](math.Pi/2) * sqrt(p)
	v := T(1)
	if beta > cos(2*u) {
		sn := sin(u)
		difference := 1 - beta
		v = sqrt(T(difference*difference)+T(4*beta*(sn*sn))) / (2 * sn * cos(u))
	}
	return finite(v)
}

// AmplificationFixedUniformEnd returns the dimensionless fixed-end uniform-load
// end-moment ratio 3*(sin(u)-u*cos(u))/(u^2*sin(u)), u=(pi/2)*sqrt(p), limit 1.
// InvalidInputError names p unless finite in [0,4); overflow gives NotFiniteError.
func AmplificationFixedUniformEnd[T Float](p T) (T, error) {
	return beamFixedUniform(p, false)
}

// AmplificationFixedUniformMid returns the dimensionless fixed-end uniform-load
// midspan moment ratio 6*(u-sin(u))/(u^2*sin(u)), u=(pi/2)*sqrt(p), limit 1.
// InvalidInputError names p unless finite in [0,4); overflow gives NotFiniteError.
func AmplificationFixedUniformMid[T Float](p T) (T, error) {
	return beamFixedUniform(p, true)
}

// AmplificationFixedPointLoad returns the dimensionless fixed-end central-load
// moment ratio tan(u/2)/(u/2), u=(pi/2)*sqrt(p), with limit 1 at zero.
// InvalidInputError names p unless finite in [0,4); overflow gives NotFiniteError.
func AmplificationFixedPointLoad[T Float](p T) (T, error) {
	if err := checkBeamP(p, true); err != nil {
		return 0, err
	}
	h := (fromF64[T](math.Pi/2) * sqrt(p)) * T(0.5)
	if h > 0 {
		return finite(tan(h) / h)
	}
	return finite(T(1))
}

// p always uses the pinned Euler load, including for fixed ends.
func checkBeamP[T Float](p T, fixed bool) error {
	if err := checkNonnegative("p", p); err != nil {
		return err
	}
	limit := T(choose(fixed, 4, 1))
	if p >= limit {
		return &InvalidInputError{Name: "p", Reason: choose(fixed, "must be less than 4", "must be less than 1")}
	}
	return nil
}

func beamFixedUniform[T Float](p T, mid bool) (T, error) {
	if err := checkBeamP(p, true); err != nil {
		return 0, err
	}
	if p == 0 {
		return 1, nil
	}
	u := fromF64[T](math.Pi/2) * sqrt(p)
	factor := T(choose(mid, 6, 3))
	if u <= 1 {
		// Divide the series by u^3 before evaluation to preserve tiny inputs.
		z := u * u
		term := 1 / factor
		sum := term
		for n := 1; n <= 16; n++ {
			term = -term * z / T((2*n+2)*(2*n+3))
			if !mid {
				term = term * T(n+1) / T(n)
			}
			next := sum + term
			if next == sum {
				break
			}
			sum = next
		}
		return finite(factor * sum / (sin(u) / u))
	}
	sn := sin(u)
	numerator := u - sn
	if !mid {
		numerator = sn - T(u*cos(u))
	}
	return finite(factor * numerator / (u * u * sn))
}

// DeflectionAmplificationUniformLoad returns the dimensionless pinned uniform-load
// deflection ratio 24*(sec(u)-1-u^2/2)/(5*u^4), u=(pi/2)*sqrt(p), limit 1.
// InvalidInputError names p unless finite in [0,1); overflow gives NotFiniteError.
func DeflectionAmplificationUniformLoad[T Float](p T) (T, error) {
	if err := checkBeamP(p, false); err != nil {
		return 0, err
	}
	return beamDeflectionRatio(fromF64[T](math.Pi/2)*sqrt(p), true)
}

// DeflectionAmplificationPointLoad returns the dimensionless pinned central-load
// deflection ratio 3*(tan(u)-u)/u^3, u=(pi/2)*sqrt(p), with limit 1 at zero.
// InvalidInputError names p unless finite in [0,1); overflow gives NotFiniteError.
func DeflectionAmplificationPointLoad[T Float](p T) (T, error) {
	if err := checkBeamP(p, false); err != nil {
		return 0, err
	}
	return beamDeflectionRatio(fromF64[T](math.Pi/2)*sqrt(p), false)
}

// DeflectionAmplificationFixedUniformLoad returns the dimensionless fixed-end
// uniform-load deflection ratio 12*(2*u*tan(u/2)-u^2)/u^4, u=(pi/2)*sqrt(p), limit 1.
// InvalidInputError names p unless finite in [0,4); overflow gives NotFiniteError.
func DeflectionAmplificationFixedUniformLoad[T Float](p T) (T, error) {
	if err := checkBeamP(p, true); err != nil {
		return 0, err
	}
	return beamDeflectionRatio(fromF64[T](math.Pi/2)*sqrt(p)*T(0.5), false)
}

// DeflectionAmplificationFixedPointLoad returns the dimensionless fixed-end
// central-load deflection ratio 12*(2*tan(u/2)-u)/u^3, u=(pi/2)*sqrt(p), limit 1.
// InvalidInputError names p unless finite in [0,4); overflow gives NotFiniteError.
func DeflectionAmplificationFixedPointLoad[T Float](p T) (T, error) {
	return DeflectionAmplificationFixedUniformLoad(p)
}

func beamDeflectionRatio[T Float](u T, uniform bool) (T, error) {
	z := u * u
	if u <= 1 {
		// Normalize by the leading power before summing; zero needs no division.
		term := T(1)
		sum := term
		for n := 1; n <= 16; n++ {
			numerator, denominator := n+1, n*(2*n+2)*(2*n+3)
			if uniform {
				m := 2*n + 2
				b := (m + 2) * (m + 1)
				numerator, denominator = b-2, (m*(m-1)-2)*b
			}
			term = -term * z * T(numerator) / T(denominator)
			next := sum + term
			if next == sum {
				break
			}
			sum = next
		}
		return finite(sum / cos(u))
	}
	if uniform {
		return finite(24 * (1/cos(u) - 1 - T(z*0.5)) / (5 * z * z))
	}
	return finite(3 * (tan(u) - u) / (u * z))
}
