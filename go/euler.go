package stability

import "math"

// EulerLoad gives pi² E I / L_eff² in force units (E: stress, I: length⁴).
// InvalidInputError names the first nonpositive or nonfinite input; overflow gives NotFiniteError.
func EulerLoad[T Float](e, i, lEff T) (T, error) {
	for _, v := range []struct {
		name  string
		value T
	}{{"e", e}, {"i", i}, {"l_eff", lEff}} {
		if err := checkPositive(v.name, v.value); err != nil {
			return 0, err
		}
	}
	q := fromF64[T](math.Pi) / lEff
	return finite(q * q * e * i)
}

// EulerStress gives pi² E / slenderness² in the stress units of E.
// InvalidInputError names the first nonpositive or nonfinite input; overflow gives NotFiniteError.
func EulerStress[T Float](e, slenderness T) (T, error) {
	if err := checkPositive("e", e); err != nil {
		return 0, err
	}
	if err := checkPositive("slenderness", slenderness); err != nil {
		return 0, err
	}
	q := fromF64[T](math.Pi) / slenderness
	return finite(q * q * e)
}

// EulerSlenderness gives dimensionless pi sqrt(E) / sqrt(stress), with consistent stress units.
// InvalidInputError names the first nonpositive or nonfinite input; overflow gives NotFiniteError.
func EulerSlenderness[T Float](e, stress T) (T, error) {
	if err := checkPositive("e", e); err != nil {
		return 0, err
	}
	if err := checkPositive("stress", stress); err != nil {
		return 0, err
	}
	return finite(fromF64[T](math.Pi) * (sqrt(e) / sqrt(stress)))
}

// EulerLoadFoundation returns [P,m], minimizing P=pi² E I m²/l²+k_f l²/(m² pi²).
// P is force, m is dimensionless, and kf is force/length² in consistent units.
// InvalidInputError names the first invalid input (kf may be zero); overflow gives NotFiniteError.
func EulerLoadFoundation[T Float](e, i, l, kf T) ([2]T, error) {
	for _, v := range []struct {
		name  string
		value T
	}{{"e", e}, {"i", i}, {"l", l}} {
		if err := checkPositive(v.name, v.value); err != nil {
			return [2]T{}, err
		}
	}
	if err := checkNonnegative("k_f", kf); err != nil {
		return [2]T{}, err
	}
	pi := fromF64[T](math.Pi)
	q := pi / l
	base := q * q * e * i
	if kf == 0 {
		p, err := finite(base)
		return [2]T{p, 1}, err
	}
	rootEI := sqrt(e) * sqrt(i)
	mStar := (l / pi) * sqrt(sqrt(kf)/rootEI)
	m0 := fmax(floor(mStar), 1)
	m1 := m0 + 1
	p0 := T(base*m0*m0) + kf*l*l/(m0*m0*pi*pi)
	p1 := T(base*m1*m1) + kf*l*l/(m1*m1*pi*pi)
	if p1 < p0 {
		p, err := finite(p1)
		return [2]T{p, m1}, err
	}
	p, err := finite(p0)
	return [2]T{p, m0}, err
}

// SteppedColumnFactor gives the dimensionless first root of
// n1 cos(k1 l1) cos(k2 l2) - n2 (k1/k2) sin(k1 l1) sin(k2 l2)=0,
// where kj=sqrt(factor*nj/(E*Ij)); E, I, length and force use consistent units.
// InvalidInputError names the first nonpositive or nonfinite input; NotFiniteError
// marks unrepresentable values and NotConvergedError marks an invalid bracket or search.
func SteppedColumnFactor[T Float](e, i1, l1, n1, i2, l2, n2 T) (T, error) {
	for _, v := range []struct {
		name  string
		value T
	}{{"e", e}, {"i1", i1}, {"l1", l1}, {"n1", n1}, {"i2", i2}, {"l2", l2}, {"n2", n2}} {
		if err := checkPositive(v.name, v.value); err != nil {
			return 0, err
		}
	}
	halfPi := fromF64[T](math.Pi / 2)
	q1, q2 := halfPi/l1, halfPi/l2
	hi, err := finite(fmin(q1*q1*e*i1/n1, q2*q2*e*i2/n2))
	if err != nil {
		return 0, err
	}
	r, err := finite(sqrt((n1 * i2) / (n2 * i1)))
	if err != nil {
		return 0, err
	}
	v, err := bisect(func(value T) T {
		a := sqrt(value*n1/(e*i1)) * l1
		b := sqrt(value*n2/(e*i2)) * l2
		return T(n2*r*sin(a)*sin(b)) - n1*cos(a)*cos(b)
	}, 0, hi)
	if err != nil {
		return 0, err
	}
	return finite(v)
}
