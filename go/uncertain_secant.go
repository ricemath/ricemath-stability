package stability

import "math"

// This file holds the uncertainty forms of the four secant formulas. The
// maximum stress has a closed-form gradient; the yield stress is a root, so its
// gradient is the implicit slope of the equation that is solved.

var errNoSlope = "the root has no finite single slope"

// secantRangeWarning warns for the first input whose two-deviation edge reaches
// a limit. kind 1 warns at edge <= 0, kind 2 at edge < 0, kind 0 never.
func secantRangeWarning(v, u []float64, names []string, kind []int) *Warning {
	for i := range v {
		edge := v[i] - 2.0*u[i]
		hit := (kind[i] == 1 && edge <= 0) || (kind[i] == 2 && edge < 0)
		if u[i] > 0 && hit {
			return warningFor(names[i])
		}
	}
	return nil
}

func sigmaUpperWarning(sigma, e, slenderness, sd float64) *Warning {
	top := slenderness * 0.5 * math.Sqrt((sigma+2.0*sd)/e)
	if sd > 0 && top >= math.Pi/2 {
		return warningFor("sigma")
	}
	return nil
}

func endsWarning(a, b, ua, ub float64) *Warning {
	if ua > 0 && math.Abs(a)+2.0*ua > b {
		return warningFor("ecc_a")
	}
	if ub > 0 && b-2.0*ub < math.Abs(a) {
		return warningFor("ecc_b")
	}
	return nil
}

// ---- secant_max_stress ----

var secantMaxStressFn = &seamFn{
	names: []string{"sigma", "e", "slenderness", "ecc"},
	plain: func(v []float64) (float64, error) { return SecantMaxStress(v[0], v[1], v[2], v[3]) },
	body: func(c *covariance, v, u []float64, value float64, full bool) (Propagated[float64], error) {
		sg, e, l, ec := v[0], v[1], v[2], v[3]
		x := l * 0.5 * math.Sqrt(sg/e)
		cs := math.Cos(x)
		k := ec * math.Sin(x) * x / (cs * cs)
		g := []float64{1.0 + ec/cs + 0.5*k, -0.5 * sg * k / e, sg * k / l, sg / cs}
		warning := sigmaUpperWarning(sg, e, l, u[0])
		if warning == nil {
			warning = secantRangeWarning(v, u, secantMaxStressNames, []int{2, 1, 1, 2})
		}
		return finishF64(c, value, g, warning, full)
	},
}

var secantMaxStressNames = []string{"sigma", "e", "slenderness", "ecc"}

func secantMaxStressPlain[T Float](v []T) (T, error) { return SecantMaxStress(v[0], v[1], v[2], v[3]) }

// SecantMaxStressU is the first-order uncertainty of SecantMaxStress.
func SecantMaxStressU[T Float](sigma, e, slenderness, ecc Measured[T]) (Uncertain[T], error) {
	return runSeamU(secantMaxStressFn, secantMaxStressPlain[T], sigma, e, slenderness, ecc)
}

// SecantMaxStressPropagate is SecantMaxStressU with slices, a correlation matrix and the full gradient.
func SecantMaxStressPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSeam(secantMaxStressFn, secantMaxStressPlain[T], values, devs, corr, true)
}

// ---- secant_yield_stress ----

var secantYieldStressNames = []string{"yield_stress", "e", "slenderness", "ecc"}

var secantYieldStressFn = &seamFn{
	names: secantYieldStressNames,
	plain: func(v []float64) (float64, error) { return SecantYieldStress(v[0], v[1], v[2], v[3]) },
	body: func(c *covariance, v, u []float64, value float64, full bool) (Propagated[float64], error) {
		y, e, l, ec := v[0], v[1], v[2], v[3]
		s := value
		x := l * 0.5 * math.Sqrt(s/e)
		cs, sn := math.Cos(x), math.Sin(x)
		gs := cs + (y-s)*sn*x/(2.0*s) + ec
		if !(gs > 0 && !math.IsInf(gs, 0)) {
			return Propagated[float64]{}, &UnavailableError{Reason: errNoSlope}
		}
		common := (s - y) * sn * x
		g := []float64{cs / gs, -common / (2.0 * e) / gs, common / l / gs, -s / gs}
		return finishF64(c, value, g, secantRangeWarning(v, u, secantYieldStressNames, []int{1, 1, 1, 1}), full)
	},
}

func secantYieldStressPlain[T Float](v []T) (T, error) {
	return SecantYieldStress(v[0], v[1], v[2], v[3])
}

// SecantYieldStressU is the first-order uncertainty of SecantYieldStress.
func SecantYieldStressU[T Float](yieldStress, e, slenderness, ecc Measured[T]) (Uncertain[T], error) {
	return runSeamU(secantYieldStressFn, secantYieldStressPlain[T], yieldStress, e, slenderness, ecc)
}

// SecantYieldStressPropagate is SecantYieldStressU with slices, a correlation matrix and the full gradient.
func SecantYieldStressPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSeam(secantYieldStressFn, secantYieldStressPlain[T], values, devs, corr, true)
}

// ---- secant_max_stress_unequal ----

var secantMaxUnequalNames = []string{"sigma", "e", "slenderness", "ecc_a", "ecc_b"}

// secantAmplification returns the amplification and its slopes in u and beta.
func secantAmplification(u, beta float64) (float64, float64, float64) {
	c, sn := math.Cos(u), math.Sin(u)
	cc := c*c - sn*sn
	if beta > cc {
		d := 2.0 * sn * c
		h := math.Hypot((1.0+beta)*sn, (1.0-beta)*c)
		hU := 2.0 * beta * d / h
		return h / d, hU/d - 2.0*h*cc/(d*d), (beta - cc) / (h * d)
	}
	return 1, 0, 0
}

var secantMaxUnequalFn = &seamFn{
	names: secantMaxUnequalNames,
	plain: func(v []float64) (float64, error) { return SecantMaxStressUnequal(v[0], v[1], v[2], v[3], v[4]) },
	body: func(c *covariance, v, u []float64, value float64, full bool) (Propagated[float64], error) {
		sg, e, l, a, b := v[0], v[1], v[2], v[3], v[4]
		x := l * 0.5 * math.Sqrt(sg/e)
		beta := 0.0
		if b > 0 {
			beta = a / b
		}
		amp, ampU, ampB := secantAmplification(x, beta)
		g := []float64{
			1.0 + b*amp + 0.5*b*ampU*x,
			-0.5 * sg * b * ampU * x / e,
			sg * b * ampU * x / l,
			0, sg * (amp - beta*ampB),
		}
		if b > 0 {
			g[3] = sg * ampB
		}
		warning := firstWarning(
			sigmaUpperWarning(sg, e, l, u[0]),
			secantRangeWarning(v, u, secantMaxUnequalNames, []int{2, 1, 1, 0, 0}),
			endsWarning(a, b, u[3], u[4]),
		)
		return finishF64(c, value, g, warning, full)
	},
}

func secantMaxUnequalPlain[T Float](v []T) (T, error) {
	return SecantMaxStressUnequal(v[0], v[1], v[2], v[3], v[4])
}

// SecantMaxStressUnequalU is the first-order uncertainty of SecantMaxStressUnequal.
func SecantMaxStressUnequalU[T Float](sigma, e, slenderness, eccA, eccB Measured[T]) (Uncertain[T], error) {
	return runSeamU(secantMaxUnequalFn, secantMaxUnequalPlain[T], sigma, e, slenderness, eccA, eccB)
}

// SecantMaxStressUnequalPropagate is SecantMaxStressUnequalU with slices, a correlation matrix and the full gradient.
func SecantMaxStressUnequalPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSeam(secantMaxUnequalFn, secantMaxUnequalPlain[T], values, devs, corr, true)
}

// ---- secant_yield_stress_unequal ----

var secantYieldUnequalNames = []string{"yield_stress", "e", "slenderness", "ecc_a", "ecc_b"}

var secantYieldUnequalFn = &seamFn{
	names: secantYieldUnequalNames,
	plain: func(v []float64) (float64, error) { return SecantYieldStressUnequal(v[0], v[1], v[2], v[3], v[4]) },
	body: func(c *covariance, v, u []float64, value float64, full bool) (Propagated[float64], error) {
		yv, ev, l, a, b := v[0], v[1], v[2], v[3], v[4]
		warning := firstWarning(
			secantRangeWarning(v, u, secantYieldUnequalNames, []int{1, 1, 1, 0, 0}),
			endsWarning(a, b, u[3], u[4]),
		)
		if b == 0 || a+b == 0 {
			// min(Euler stress, y/(1+b)): a corner where they meet; the larger side gives std_dev.
			va, vb := yv/(1.0+b), piSquared*ev/(l*l)
			ga := []float64{1.0 / (1.0 + b), 0, 0, 0, -yv / ((1.0 + b) * (1.0 + b))}
			gb := []float64{0, piSquared / (l * l), -2.0 * vb / l, 0, 0}
			gq := []float64{-ga[0], gb[1], gb[2], 0, -ga[4]}
			gap := vb - va
			sdq := c.deviation(gq)
			g := ga
			if gap < 0 {
				g = gb
			}
			if sdq > 0 && math.Abs(gap) <= 2.0*sdq {
				g = ga
				if c.deviation(gb) > c.deviation(ga) {
					g = gb
				}
				top, name := 0.0, secantYieldUnequalNames[0]
				for i, gi := range gq {
					if t := math.Abs(gi * u[i]); t > top {
						top, name = t, secantYieldUnequalNames[i]
					}
				}
				warning = warningFor(name)
			}
			return finishF64(c, value, g, warning, full)
		}
		s := value
		x := l * 0.5 * math.Sqrt(s/ev)
		beta := a / b
		cs, sn := math.Cos(x), math.Sin(x)
		cc := cs*cs - sn*sn
		f, fU, h, hU, hB := 1.0, 0.0, 1.0, 0.0, 0.0
		if beta > cc {
			h = math.Hypot((1.0+beta)*sn, (1.0-beta)*cs)
			dd := 2.0 * sn * cs
			f, fU, hU, hB = dd, 2.0*cc, 2.0*beta*dd/h, (beta-cc)/h
		}
		uS := x / (2.0 * s)
		bracket := (s-yv)*fU + s*b*hU
		gs := f + (s-yv)*fU*uS + b*h + s*b*hU*uS
		if !(gs > 0 && !math.IsInf(gs, 0)) {
			return Propagated[float64]{}, &UnavailableError{Reason: errNoSlope}
		}
		g := []float64{
			f / gs,
			bracket * x / (2.0 * ev) / gs,
			-bracket * x / l / gs,
			-s * hB / gs,
			-s * (h - beta*hB) / gs,
		}
		return finishF64(c, value, g, warning, full)
	},
}

func secantYieldUnequalPlain[T Float](v []T) (T, error) {
	return SecantYieldStressUnequal(v[0], v[1], v[2], v[3], v[4])
}

// SecantYieldStressUnequalU is the first-order uncertainty of SecantYieldStressUnequal.
func SecantYieldStressUnequalU[T Float](yieldStress, e, slenderness, eccA, eccB Measured[T]) (Uncertain[T], error) {
	return runSeamU(secantYieldUnequalFn, secantYieldUnequalPlain[T], yieldStress, e, slenderness, eccA, eccB)
}

// SecantYieldStressUnequalPropagate is SecantYieldStressUnequalU with slices, a correlation matrix and the full gradient.
func SecantYieldStressUnequalPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSeam(secantYieldUnequalFn, secantYieldUnequalPlain[T], values, devs, corr, true)
}
