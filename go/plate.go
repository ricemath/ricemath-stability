package stability

import "math"

// PlateKCompression returns dimensionless [k,m], minimizing
// k=(m/alpha+alpha/m)^2 over the two modes next to alpha=a/b. Ties keep smaller m.
// InvalidInputError names nonfinite or nonpositive alpha; NotFiniteError reports overflow.
func PlateKCompression[T Float](alpha T) ([2]T, error) {
	if err := checkPositive("alpha", alpha); err != nil {
		return [2]T{}, err
	}
	m := fmax(floor(alpha), 1)
	return plateSmaller(compressionK(m, alpha), m, compressionK(m+1, alpha), m+1)
}

// PlateKBiaxial returns dimensionless [k,m], minimizing (mu+1)^2/(mu+phi),
// where mu=(m/alpha)^2, alpha=a/b and phi=sigma_y/sigma_x. Ties keep smaller m.
// InvalidInputError names nonfinite or nonpositive alpha, or nonfinite phi or
// phi>2. NotFiniteError reports overflow.
func PlateKBiaxial[T Float](alpha, phi T) ([2]T, error) {
	if err := checkPositive("alpha", alpha); err != nil {
		return [2]T{}, err
	}
	if err := checkDomain("phi", phi, phi <= 2, "must be finite and at most 2"); err != nil {
		return [2]T{}, err
	}
	x := alpha * sqrt(fmax(1-T(2*phi), 0))
	m := fmax(floor(x), 1)
	return plateSmaller(biaxialK(m, alpha, phi), m, biaxialK(m+1, alpha, phi), m+1)
}

// PlateCriticalStress returns k*pi^2*e/(12*(1-nu^2))*(t/b)^2, in units of e.
// k and nu are dimensionless; thickness t and width b use the same length units.
// InvalidInputError names the first nonfinite or nonpositive k, e, t or b,
// or nu outside (-1,0.5]. NotFiniteError reports a nonfinite result.
func PlateCriticalStress[T Float](k, e, nu, t, b T) (T, error) {
	if err := positives([]string{"k", "e"}, k, e); err != nil {
		return 0, err
	}
	if err := plateNu(nu); err != nil {
		return 0, err
	}
	if err := positives([]string{"t", "b"}, t, b); err != nil {
		return 0, err
	}
	r, p := t/b, fromF64[T](math.Pi)
	return finite(k * (p * p) * e / (12 * ((1 - nu) * (1 + nu))) * r * r)
}

func plateNu[T Float](nu T) error {
	return checkDomain("nu", nu, nu > -1 && nu <= T(0.5), "must be finite, greater than -1 and at most 1/2")
}

func compressionK[T Float](m, alpha T) T {
	v := m/alpha + alpha/m
	return v * v
}

func biaxialK[T Float](m, alpha, phi T) T {
	mu := (m / alpha) * (m / alpha)
	den := mu + phi
	if den <= 0 {
		return fromF64[T](math.Inf(1))
	}
	sum := mu + 1
	return (sum * sum) / den
}

func plateSmaller[T Float](k0, m0, k1, m1 T) ([2]T, error) {
	k, m := k0, m0
	if k1 < k0 {
		k, m = k1, m1
	}
	if _, err := finite(k); err != nil {
		return [2]T{}, err
	}
	if _, err := finite(m); err != nil {
		return [2]T{}, err
	}
	return [2]T{k, m}, nil
}

// PlateKCompressionClamped returns dimensionless [k,m] for simply supported
// loaded edges and clamped unloaded edges, with alpha=a/b. Each mode solves
// z*tan(z)+R*tanh(R)=0, R=sqrt(z^2+2*Q^2), Q=m*pi/(2*alpha), then
// k=(2*(z^2+Q^2)/(pi*Q))^2. Ties keep smaller m. InvalidInputError names
// nonfinite or nonpositive alpha; NotFiniteError reports overflow;
// NotConvergedError reports unrepresentable modes or root failure.
func PlateKCompressionClamped[T Float](alpha T) ([2]T, error) {
	if err := checkPositive("alpha", alpha); err != nil {
		return [2]T{}, err
	}
	lo := fmax(floor(alpha/fromF64[T](0.7)), 1)
	hi, err := finite(floor(alpha/fromF64[T](0.6)) + 1)
	if err != nil {
		return [2]T{}, err
	}
	if hi >= 2/epsilon[T]() {
		return [2]T{}, &NotConvergedError{Steps: 0}
	}
	for hi-lo > 256 {
		mid := lo + floor((hi-lo)*T(0.5))
		k0, e0 := clampedK(alpha, mid)
		if e0 != nil {
			return [2]T{}, e0
		}
		k1, e1 := clampedK(alpha, mid+1)
		if e1 != nil {
			return [2]T{}, e1
		}
		if k0 <= k1 {
			hi = mid
		} else {
			lo = mid + 1
		}
	}
	k, err := clampedK(alpha, lo)
	if err != nil {
		return [2]T{}, err
	}
	best := [2]T{k, lo}
	for m := lo + 1; m <= hi; m++ {
		next, e := clampedK(alpha, m)
		if e != nil {
			return [2]T{}, e
		}
		best, err = plateSmaller(best[0], best[1], next, m)
		if err != nil {
			return [2]T{}, err
		}
	}
	return best, nil
}

func clampedK[T Float](alpha, m T) (T, error) {
	p := fromF64[T](math.Pi)
	q, err := finite(fromF64[T](math.Pi/2) / (alpha / m))
	if err != nil {
		return 0, err
	}
	factor := 2 / p
	leading := factor * q
	if _, err = finite(leading * leading); err != nil {
		return 0, err
	}
	z, err := bisect(func(z T) T {
		r := hypot(z, sqrt(T(2))*q)
		hyperbolic := fromF64[T](math.Tanh(float64(r)))
		return -(T(z/r*sin(z)) + T(hyperbolic*cos(z)))
	}, fromF64[T](math.Pi/2), p)
	if err != nil {
		return 0, err
	}
	v := factor * (T(z*(z/q)) + q)
	return finite(v * v)
}

// PlateKCompressionFreeEdge returns dimensionless k for simply supported loaded
// edges and one simply supported and one free unloaded edge. alpha=a/b and nu
// are dimensionless. It finds the lowest zero of b*u^2*tanh(a)*cos(b)-a*v^2*sin(b),
// with q=pi/alpha, s=pi*sqrt(k), a=sqrt(s*q+q^2), b=sqrt(s*q-q^2),
// u=a^2-nu*q^2 and v=b^2+nu*q^2. InvalidInputError names nonpositive or
// nonfinite alpha, nu outside [0,0.5], or alpha when no bracket is found.
// NotFiniteError reports overflow; NotConvergedError reports root failure.
func PlateKCompressionFreeEdge[T Float](alpha, nu T) (T, error) {
	if err := checkPositive("alpha", alpha); err != nil {
		return 0, err
	}
	if err := plateNu(nu); err != nil {
		return 0, err
	}
	if nu < 0 {
		return 0, &InvalidInputError{Name: "nu", Reason: "must be nonnegative"}
	}
	lo, err := finite(1 / (alpha * alpha))
	if err != nil {
		return 0, err
	}
	hi, err := finite((alpha + 1/alpha) * (alpha + 1/alpha))
	if err != nil {
		return 0, err
	}
	ratio := fromF64[T](math.Exp(math.Log(float64(hi)/float64(lo)) / 64))
	kp := lo * ratio
	fp, err := freeEdgeF(alpha, nu, kp)
	if err != nil {
		return 0, err
	}
	for step := 2; step <= 64; step++ {
		k := kp * ratio
		if step == 64 {
			k = hi
		}
		f, e := freeEdgeF(alpha, nu, k)
		if e != nil {
			return 0, e
		}
		if fp == 0 {
			return kp, nil
		}
		if (fp < 0 && f > 0) || (fp > 0 && f < 0) {
			sign := T(1)
			if fp > 0 {
				sign = -1
			}
			return bisect(func(x T) T {
				v, e := freeEdgeF(alpha, nu, x)
				if e != nil {
					return fromF64[T](math.NaN())
				}
				return sign * v
			}, kp, k)
		}
		kp, fp = k, f
	}
	return 0, &InvalidInputError{Name: "alpha", Reason: "the lowest root is not inside the search interval"}
}

func freeEdgeF[T Float](alpha, nu, k T) (T, error) {
	q := math.Pi / float64(alpha)
	s := math.Pi * math.Sqrt(float64(k))
	a := math.Sqrt(float64(s*q) + float64(q*q))
	b := math.Sqrt(math.Max(float64(s*q)-float64(q*q), 0))
	u := float64(a*a) - float64(float64(nu)*q*q)
	v := float64(b*b) + float64(float64(nu)*q*q)
	return finite(fromF64[T](float64(b*(u*u)*math.Tanh(a)*math.Cos(b)) - float64(a*(v*v)*math.Sin(b))))
}
