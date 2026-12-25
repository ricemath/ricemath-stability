package stability

import (
	"fmt"
	"math"
)

// This file holds the uncertainty forms of the plate coefficient functions.
// The coefficient k and the half-wave number m are two outputs. At a crossing
// of two neighboring half-wave numbers k has a corner and m jumps, so m is
// unavailable (Err set). Derivatives use float64 and are rounded once to T.

// PlateKUncertain holds the coefficient and the half-wave number.
type PlateKUncertain[T Float] struct {
	K, M Uncertain[T]
}

// PlateKPropagated holds both outputs with their gradients in plain-argument order.
type PlateKPropagated[T Float] struct {
	K, M Propagated[T]
}

type plateBuild[T Float] func(c *covariance, plain [2]T, v, u []float64) (own, crossing []float64, warning *Warning, err error)

func plateKM[T Float](names []string, values, devs []T, corr [][]T, full bool, plainFn func() ([2]T, error), build plateBuild[T]) (PlateKPropagated[T], error) {
	n := len(names)
	if len(values) != n || len(devs) != n {
		return PlateKPropagated[T]{}, &InvalidInputError{Name: "values", Reason: fmt.Sprintf("need %d values and %d standard deviations", n, n)}
	}
	c, err := newCovariance(devs, corr, names)
	if err != nil {
		return PlateKPropagated[T]{}, err
	}
	plain, err := plainFn()
	if err != nil {
		return PlateKPropagated[T]{}, err
	}
	v, u := make([]float64, n), make([]float64, n)
	for i := range values {
		v[i], u[i] = float64(values[i]), float64(devs[i])
	}
	own, crossing, warning, err := build(c, plain, v, u)
	if err != nil {
		return PlateKPropagated[T]{}, err
	}
	var k, m Propagated[T]
	if crossing != nil {
		k = seamResult(c, plain[0], [][]float64{own, crossing}, 0, 0, "alpha", full)
		m = Propagated[T]{Uncertain: unavailable[T]("m: the half-wave number jumps within two standard deviations of a mode crossing")}
	} else {
		if k, err = finish(c, plain[0], own, warning, full); err != nil {
			k = Propagated[T]{Uncertain: unavailable[T]("input gradient or propagated std_dev is not finite")}
		}
		if m, err = finish(c, plain[1], make([]float64, n), warning, full); err != nil {
			m = Propagated[T]{Uncertain: unavailable[T]("input gradient or propagated std_dev is not finite")}
		}
	}
	if _, err := Available(k.Uncertain, m.Uncertain); err != nil {
		return PlateKPropagated[T]{}, err
	}
	return PlateKPropagated[T]{K: k, M: m}, nil
}

func plateU[T Float](names []string, in []Measured[T], plainFn func() ([2]T, error), build plateBuild[T]) (PlateKUncertain[T], error) {
	values, devs := make([]T, len(in)), make([]T, len(in))
	for i, m := range in {
		values[i], devs[i] = m.Value, m.StdDev
	}
	p, err := plateKM(names, values, devs, nil, false, plainFn, build)
	if err != nil {
		return PlateKUncertain[T]{}, err
	}
	return PlateKUncertain[T]{K: p.K.Uncertain, M: p.M.Uncertain}, nil
}

// plateArity wraps a plain call so that a wrong slice length is an input error.
func plateArity[T Float](values []T, n int, plain func(v []T) ([2]T, error)) func() ([2]T, error) {
	return func() ([2]T, error) {
		if len(values) != n {
			return [2]T{}, &InvalidInputError{Name: "values", Reason: fmt.Sprintf("need %d values and %d standard deviations", n, n)}
		}
		return plain(values)
	}
}

// otherMode is the neighbor of the selected mode in the pair max(floor(x),1), +1.
func otherMode(selected, x float64) float64 {
	if math.Float64bits(selected) == math.Float64bits(math.Max(math.Floor(x), 1)+1) {
		return selected - 1
	}
	return selected + 1
}

var plateAlpha = []string{"alpha"}

func compressionBuild[T Float](c *covariance, plain [2]T, v, u []float64) (dOwn, dCross []float64, note *Warning, failure error) {
	alpha := v[0]
	candidate := func(m float64) (float64, []float64) {
		w := m/alpha + alpha/m
		return w * w, []float64{2.0 * w * (1.0/m - m/(alpha*alpha))}
	}
	selected := float64(plain[1])
	kOwn, own := candidate(selected)
	kOther, other := candidate(otherMode(selected, alpha))
	var crossing []float64
	if c.nearSeam(kOwn-kOther, []float64{own[0] - other[0]}) {
		crossing = other
	}
	return own, crossing, warnPositive(v, u, plateAlpha, 0), nil
}

// PlateKCompressionU is the first-order uncertainty of both outputs of PlateKCompression.
func PlateKCompressionU[T Float](alpha Measured[T]) (PlateKUncertain[T], error) {
	return plateU(plateAlpha, []Measured[T]{alpha}, func() ([2]T, error) { return PlateKCompression(alpha.Value) }, compressionBuild[T])
}

// PlateKCompressionPropagate is PlateKCompressionU with slices, a correlation matrix and full gradients.
func PlateKCompressionPropagate[T Float](values, devs []T, corr [][]T) (PlateKPropagated[T], error) {
	return plateKM(plateAlpha, values, devs, corr, true, plateArity(values, 1, func(v []T) ([2]T, error) { return PlateKCompression(v[0]) }), compressionBuild[T])
}

var biaxialNames = []string{"alpha", "phi"}

func biaxialBuild[T Float](c *covariance, plain [2]T, v, u []float64) (dOwn, dCross []float64, note *Warning, failure error) {
	alpha, phi := v[0], v[1]
	candidate := func(m float64) (float64, []float64, bool) {
		mu := (m / alpha) * (m / alpha)
		den := mu + phi
		if den <= 0 {
			return 0, nil, false
		}
		s := mu + 1.0
		dk := s * (mu + 2.0*phi - 1.0) / (den * den)
		return s * s / den, []float64{dk * (-2.0 * mu / alpha), -s * s / (den * den)}, true
	}
	selected := float64(plain[1])
	x := alpha * math.Sqrt(math.Max(1.0-2.0*phi, 0))
	kOwn, own, ok := candidate(selected)
	if !ok {
		return nil, nil, nil, &UnavailableError{Reason: "alpha: the selected mode has a zero denominator"}
	}
	var crossing []float64
	if kOther, other, ok := candidate(otherMode(selected, x)); ok &&
		c.nearSeam(kOwn-kOther, []float64{own[0] - other[0], own[1] - other[1]}) {
		crossing = other
	}
	warning := firstWarning(warnPositive(v, u, biaxialNames, 0), warnRange(phi, u[1], "phi", math.Inf(-1), 2))
	return own, crossing, warning, nil
}

// PlateKBiaxialU is the first-order uncertainty of both outputs of PlateKBiaxial.
func PlateKBiaxialU[T Float](alpha, phi Measured[T]) (PlateKUncertain[T], error) {
	return plateU(biaxialNames, []Measured[T]{alpha, phi}, func() ([2]T, error) { return PlateKBiaxial(alpha.Value, phi.Value) }, biaxialBuild[T])
}

// PlateKBiaxialPropagate is PlateKBiaxialU with slices, a correlation matrix and full gradients.
func PlateKBiaxialPropagate[T Float](values, devs []T, corr [][]T) (PlateKPropagated[T], error) {
	return plateKM(biaxialNames, values, devs, corr, true, plateArity(values, 2, func(v []T) ([2]T, error) { return PlateKBiaxial(v[0], v[1]) }), biaxialBuild[T])
}

// clampedKSlope returns k and dk/dalpha of mode m for a clamped plate.
func clampedKSlope(alpha, m float64) (k, dkdAlpha float64, err error) {
	pi := math.Pi
	q := m * pi / (2.0 * alpha)
	z, err := bisect(func(z float64) float64 {
		r := math.Hypot(z, math.Sqrt2*q)
		return -(z/r*math.Sin(z) + math.Tanh(r)*math.Cos(z))
	}, math.Pi/2, math.Pi)
	if err != nil {
		return 0, 0, err
	}
	r := math.Hypot(z, math.Sqrt2*q)
	sinZ, cosZ, th := math.Sin(z), math.Cos(z), math.Tanh(r)
	sech2 := 1.0 - th*th
	hZ := 2.0*q*q/(r*r*r)*sinZ + (z/r)*cosZ*(1.0+sech2) - th*sinZ
	hQ := -2.0*z*q/(r*r*r)*sinZ + sech2*(2.0*q/r)*cosZ
	zQ := -hQ / hZ
	v := (2.0 / pi) * (z*z/q + q)
	vQ := (2.0 / pi) * (2.0*z*zQ/q - z*z/(q*q) + 1.0)
	return v * v, 2.0 * v * vQ * (-q / alpha), nil
}

func clampedBuild[T Float](c *covariance, plain [2]T, v, u []float64) (dOwn, dCross []float64, note *Warning, failure error) {
	alpha := v[0]
	selected := float64(plain[1])
	kOwn, slope, err := clampedKSlope(alpha, selected)
	if err != nil {
		return nil, nil, nil, err
	}
	own := []float64{slope}
	var crossing []float64
	if u[0] > 0 {
		widest := 0.0
		for _, otherM := range []float64{selected - 1, selected + 1} {
			if otherM < 1 {
				continue
			}
			kOther, slopeOther, err := clampedKSlope(alpha, otherM)
			if err != nil {
				return nil, nil, nil, err
			}
			if c.nearSeam(kOwn-kOther, []float64{slope - slopeOther}) {
				if width := c.deviation([]float64{slopeOther}); crossing == nil || width > widest {
					widest, crossing = width, []float64{slopeOther}
				}
			}
		}
	}
	return own, crossing, warnPositive(v, u, plateAlpha, 0), nil
}

// PlateKCompressionClampedU is the first-order uncertainty of both outputs of PlateKCompressionClamped.
func PlateKCompressionClampedU[T Float](alpha Measured[T]) (PlateKUncertain[T], error) {
	return plateU(plateAlpha, []Measured[T]{alpha}, func() ([2]T, error) { return PlateKCompressionClamped(alpha.Value) }, clampedBuild[T])
}

// PlateKCompressionClampedPropagate is PlateKCompressionClampedU with slices, a correlation matrix and full gradients.
func PlateKCompressionClampedPropagate[T Float](values, devs []T, corr [][]T) (PlateKPropagated[T], error) {
	return plateKM(plateAlpha, values, devs, corr, true, plateArity(values, 1, func(v []T) ([2]T, error) { return PlateKCompressionClamped(v[0]) }), clampedBuild[T])
}

// ---- plate_k_compression_free_edge ----

var freeEdgeFn = &seamFn{
	names: []string{"alpha", "nu"},
	plain: func(v []float64) (float64, error) { return PlateKCompressionFreeEdge(v[0], v[1]) },
	body: func(c *covariance, v, u []float64, value float64, full bool) (Propagated[float64], error) {
		alpha, nu := v[0], v[1]
		k := value
		q := math.Pi / alpha
		s := math.Pi * math.Sqrt(k)
		a := math.Sqrt(s*q + q*q)
		b := math.Sqrt(s*q - q*q)
		uu, vv := a*a-nu*q*q, b*b+nu*q*q
		t := math.Tanh(a)
		sech2 := 1.0 - t*t
		sinB, cosB := math.Sin(b), math.Cos(b)
		fA := b*cosB*(4.0*a*uu*t+uu*uu*sech2) - vv*vv*sinB
		fB := uu*uu*t*(cosB-b*sinB) - 4.0*a*b*vv*sinB - a*vv*vv*cosB
		fQ := -4.0 * nu * q * (uu*b*t*cosB + a*vv*sinB)
		fNu := -2.0 * q * q * (uu*b*t*cosB + a*vv*sinB)
		sK := s / (2.0 * k)
		fK := fA*q*sK/(2.0*a) + fB*q*sK/(2.0*b)
		fAlpha := (fA*(s+2.0*q)/(2.0*a) + fB*(s-2.0*q)/(2.0*b) + fQ) * (-q / alpha)
		warning := firstWarning(warnPositive(v, u, []string{"alpha"}, 0), warnRange(nu, u[1], "nu", 0, 0.5))
		return finishF64(c, value, []float64{-fAlpha / fK, -fNu / fK}, warning, full)
	},
}

func freeEdgePlain[T Float](v []T) (T, error) { return PlateKCompressionFreeEdge(v[0], v[1]) }

// PlateKCompressionFreeEdgeU is the first-order uncertainty of PlateKCompressionFreeEdge.
func PlateKCompressionFreeEdgeU[T Float](alpha, nu Measured[T]) (Uncertain[T], error) {
	return runSeamU(freeEdgeFn, freeEdgePlain[T], alpha, nu)
}

// PlateKCompressionFreeEdgePropagate is PlateKCompressionFreeEdgeU with slices, a correlation matrix and the full gradient.
func PlateKCompressionFreeEdgePropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSeam(freeEdgeFn, freeEdgePlain[T], values, devs, corr, true)
}

// ---- tangent_modulus_stress ----

var tangentModulusStressFn = &seamFn{
	names: []string{"e", "sigma_02", "n", "slenderness"},
	plain: func(v []float64) (float64, error) { return TangentModulusStress(v[0], v[1], v[2], v[3]) },
	body: func(c *covariance, v, u []float64, value float64, full bool) (Propagated[float64], error) {
		e, proof, n, l := v[0], v[1], v[2], v[3]
		warning := firstWarning(
			warnPositive(v, u, []string{"e", "sigma_02"}, 0, 1),
			warnRange(n, u[2], "n", 1, math.Inf(1)),
			warnRange(l, u[3], "slenderness", 0, math.Inf(1)),
		)
		s := value
		r := s / proof
		rn := math.Pow(r, n)
		p := 0.002 * n * rn
		fS := 1.0/e + n*p/s
		fX := []float64{-s / (e * e), -n * p / proof, 0.002*rn + p*math.Log(r), 2.0 * piSquared / (l * l * l)}
		g := make([]float64, 4)
		for i, f := range fX {
			g[i] = -f / fS
		}
		return finishF64(c, value, g, warning, full)
	},
}

func tangentModulusStressPlain[T Float](v []T) (T, error) {
	return TangentModulusStress(v[0], v[1], v[2], v[3])
}

// TangentModulusStressU is the first-order uncertainty of TangentModulusStress.
func TangentModulusStressU[T Float](e, sigma02, n, slenderness Measured[T]) (Uncertain[T], error) {
	return runSeamU(tangentModulusStressFn, tangentModulusStressPlain[T], e, sigma02, n, slenderness)
}

// TangentModulusStressPropagate is TangentModulusStressU with slices, a correlation matrix and the full gradient.
func TangentModulusStressPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSeam(tangentModulusStressFn, tangentModulusStressPlain[T], values, devs, corr, true)
}
