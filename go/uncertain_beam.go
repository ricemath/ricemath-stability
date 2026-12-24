package stability

import "math"

// Forward-mode dual numbers for the beam-column derivatives. The series are
// the same truncated power series as the value formulas, evaluated in float64.

type dual struct{ v, d float64 }

func dVar(v float64) dual           { return dual{v, 1} }
func dCon(v float64) dual           { return dual{v, 0} }
func (a dual) scale(k float64) dual { return dual{a.v * k, a.d * k} }
func (a dual) add(b dual) dual      { return dual{a.v + b.v, a.d + b.d} }
func (a dual) sub(b dual) dual      { return dual{a.v - b.v, a.d - b.d} }
func (a dual) mul(b dual) dual      { return dual{a.v * b.v, a.d*b.v + a.v*b.d} }
func (a dual) quo(b dual) dual {
	return dual{a.v / b.v, (a.d*b.v - a.v*b.d) / (b.v * b.v)}
}

func (a dual) sqrt() dual {
	r := math.Sqrt(a.v)
	return dual{r, a.d / (2.0 * r)}
}

func factorialF(n int) float64 {
	f := 1.0
	for k := 1; k <= n; k++ {
		f *= float64(k)
	}
	return f
}

func seriesD(z dual, k0 int, c func(k int) float64) dual {
	sum, diff, power, lower := 0.0, 0.0, 1.0, 0.0
	for k := k0; k < k0+40; k++ {
		ck := c(k)
		sum += ck * power
		diff += ck * float64(k-k0) * lower
		lower = power
		power *= z.v
	}
	return dual{sum, diff * z.d}
}

func signF(k int) float64 {
	if k%2 == 0 {
		return 1
	}
	return -1
}

func sincD(z dual) dual {
	return seriesD(z, 0, func(k int) float64 { return signF(k) / factorialF(2*k+1) })
}

func cosD(z dual) dual {
	return seriesD(z, 0, func(k int) float64 { return signF(k) / factorialF(2*k) })
}

func restSincD(z dual) dual {
	return seriesD(z, 1, func(k int) float64 { return -signF(k) / factorialF(2*k+1) })
}

func sincMinusCosD(z dual) dual {
	return seriesD(z, 1, func(k int) float64 { return -signF(k) * float64(2*k) / factorialF(2*k+1) })
}

const (
	kP = math.Pi * math.Pi / 4.0
	kF = math.Pi * math.Pi / 16.0
)

func zp(p, k float64) dual { return dVar(p).scale(k) }

func kUniform(p float64) dual {
	z := zp(p, kP)
	s := sincD(z.scale(0.25))
	return s.mul(s).quo(cosD(z))
}
func kPoint(p float64) dual { z := zp(p, kP); return sincD(z).quo(cosD(z)) }
func kFixedEnd(p float64) dual {
	z := zp(p, kP)
	return sincMinusCosD(z).scale(3.0).quo(sincD(z))
}

func kFixedMid(p float64) dual {
	z := zp(p, kP)
	return restSincD(z).scale(6.0).quo(sincD(z))
}

func kFixedPoint(p float64) dual {
	h := zp(p, kP).scale(0.25)
	return sincD(h).quo(cosD(h))
}

func deflD(z dual, uniform bool) dual {
	one := dCon(1)
	if z.v <= 1.0 {
		term, sum := one, one
		for n := 1; n <= 16; n++ {
			var num, den float64
			if uniform {
				m := float64(2*n + 2)
				b := (m + 2.0) * (m + 1.0)
				num, den = b-2.0, (m*(m-1.0)-2.0)*b
			} else {
				f := float64(n)
				num, den = f+1.0, f*(2.0*f+2.0)*(2.0*f+3.0)
			}
			t := term.mul(z).scale(num / den)
			term = dual{-t.v, -t.d}
			sum = sum.add(term)
		}
		return sum.quo(cosD(z))
	}
	if uniform {
		return one.quo(cosD(z)).sub(one).sub(z.scale(0.5)).scale(24.0).quo(z.mul(z).scale(5.0))
	}
	return sincD(z).quo(cosD(z)).sub(one).scale(3.0).quo(z)
}

func endMomentsActive(p, beta dual) dual {
	one := dCon(1)
	z := p.scale(kP)
	s, c := sincD(z), cosD(z)
	diff := one.sub(beta)
	n := diff.mul(diff).add(beta.scale(4.0).mul(z).mul(s).mul(s)).sqrt()
	return n.quo(z.sqrt().mul(s).mul(c).scale(2.0))
}

// endMomentsGradient is the gradient of the active branch; ok is false when it is not finite.
func endMomentsGradient(p, beta float64) ([]float64, bool) {
	var g []float64
	if p <= 0.0 {
		if beta < 1.0 {
			return nil, false
		}
		g = []float64{kP * 0.5, 0.5}
	} else {
		g = []float64{endMomentsActive(dVar(p), dCon(beta)).d, endMomentsActive(dCon(p), dVar(beta)).d}
	}
	for _, x := range g {
		if math.IsNaN(x) || math.IsInf(x, 0) {
			return nil, false
		}
	}
	return g, true
}

// pFn builds the descriptor of a one-input function with a smooth derivative.
func pFn(plain func(float64) (float64, error), k func(float64) dual, high float64) *seamFn {
	return &seamFn{
		names: []string{"p"},
		plain: func(v []float64) (float64, error) { return plain(v[0]) },
		body: func(c *covariance, v, u []float64, value float64, full bool) (Propagated[float64], error) {
			return finishF64(c, value, []float64{k(v[0]).d},
				rangeWarning([]Measured[float64]{{v[0], u[0]}}, []string{"p"}, []rangeLimit{{0, high, true}}), full)
		},
	}
}

var (
	amplUniformFn   = pFn(func(p float64) (float64, error) { return AmplificationUniformLoad(p) }, kUniform, 1)
	amplPointFn     = pFn(func(p float64) (float64, error) { return AmplificationPointLoad(p) }, kPoint, 1)
	amplFixedEndFn  = pFn(func(p float64) (float64, error) { return AmplificationFixedUniformEnd(p) }, kFixedEnd, 4)
	amplFixedMidFn  = pFn(func(p float64) (float64, error) { return AmplificationFixedUniformMid(p) }, kFixedMid, 4)
	amplFixedPtFn   = pFn(func(p float64) (float64, error) { return AmplificationFixedPointLoad(p) }, kFixedPoint, 4)
	deflUniformFn   = pFn(func(p float64) (float64, error) { return DeflectionAmplificationUniformLoad(p) }, func(p float64) dual { return deflD(zp(p, kP), true) }, 1)
	deflPointFn     = pFn(func(p float64) (float64, error) { return DeflectionAmplificationPointLoad(p) }, func(p float64) dual { return deflD(zp(p, kP), false) }, 1)
	deflFixedUnifFn = pFn(func(p float64) (float64, error) { return DeflectionAmplificationFixedUniformLoad(p) }, func(p float64) dual { return deflD(zp(p, kF), false) }, 4)
	deflFixedPtFn   = pFn(func(p float64) (float64, error) { return DeflectionAmplificationFixedPointLoad(p) }, func(p float64) dual { return deflD(zp(p, kF), false) }, 4)
)

func pPlain[T Float](f func(T) (T, error)) func(v []T) (T, error) {
	return func(v []T) (T, error) { return f(v[0]) }
}

// AmplificationUniformLoadU is the first-order uncertainty of AmplificationUniformLoad.
func AmplificationUniformLoadU[T Float](p Measured[T]) (Uncertain[T], error) {
	return runSeamU(amplUniformFn, pPlain(AmplificationUniformLoad[T]), p)
}

// AmplificationUniformLoadPropagate is the Propagate form with slices and the full gradient.
func AmplificationUniformLoadPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSeam(amplUniformFn, pPlain(AmplificationUniformLoad[T]), values, devs, corr, true)
}

// AmplificationPointLoadU is the first-order uncertainty of AmplificationPointLoad.
func AmplificationPointLoadU[T Float](p Measured[T]) (Uncertain[T], error) {
	return runSeamU(amplPointFn, pPlain(AmplificationPointLoad[T]), p)
}

// AmplificationPointLoadPropagate is the Propagate form with slices and the full gradient.
func AmplificationPointLoadPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSeam(amplPointFn, pPlain(AmplificationPointLoad[T]), values, devs, corr, true)
}

// AmplificationFixedUniformEndU is the first-order uncertainty of AmplificationFixedUniformEnd.
func AmplificationFixedUniformEndU[T Float](p Measured[T]) (Uncertain[T], error) {
	return runSeamU(amplFixedEndFn, pPlain(AmplificationFixedUniformEnd[T]), p)
}

// AmplificationFixedUniformEndPropagate is the Propagate form with slices and the full gradient.
func AmplificationFixedUniformEndPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSeam(amplFixedEndFn, pPlain(AmplificationFixedUniformEnd[T]), values, devs, corr, true)
}

// AmplificationFixedUniformMidU is the first-order uncertainty of AmplificationFixedUniformMid.
func AmplificationFixedUniformMidU[T Float](p Measured[T]) (Uncertain[T], error) {
	return runSeamU(amplFixedMidFn, pPlain(AmplificationFixedUniformMid[T]), p)
}

// AmplificationFixedUniformMidPropagate is the Propagate form with slices and the full gradient.
func AmplificationFixedUniformMidPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSeam(amplFixedMidFn, pPlain(AmplificationFixedUniformMid[T]), values, devs, corr, true)
}

// AmplificationFixedPointLoadU is the first-order uncertainty of AmplificationFixedPointLoad.
func AmplificationFixedPointLoadU[T Float](p Measured[T]) (Uncertain[T], error) {
	return runSeamU(amplFixedPtFn, pPlain(AmplificationFixedPointLoad[T]), p)
}

// AmplificationFixedPointLoadPropagate is the Propagate form with slices and the full gradient.
func AmplificationFixedPointLoadPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSeam(amplFixedPtFn, pPlain(AmplificationFixedPointLoad[T]), values, devs, corr, true)
}

// DeflectionAmplificationUniformLoadU is the first-order uncertainty of DeflectionAmplificationUniformLoad.
func DeflectionAmplificationUniformLoadU[T Float](p Measured[T]) (Uncertain[T], error) {
	return runSeamU(deflUniformFn, pPlain(DeflectionAmplificationUniformLoad[T]), p)
}

// DeflectionAmplificationUniformLoadPropagate is the Propagate form with slices and the full gradient.
func DeflectionAmplificationUniformLoadPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSeam(deflUniformFn, pPlain(DeflectionAmplificationUniformLoad[T]), values, devs, corr, true)
}

// DeflectionAmplificationPointLoadU is the first-order uncertainty of DeflectionAmplificationPointLoad.
func DeflectionAmplificationPointLoadU[T Float](p Measured[T]) (Uncertain[T], error) {
	return runSeamU(deflPointFn, pPlain(DeflectionAmplificationPointLoad[T]), p)
}

// DeflectionAmplificationPointLoadPropagate is the Propagate form with slices and the full gradient.
func DeflectionAmplificationPointLoadPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSeam(deflPointFn, pPlain(DeflectionAmplificationPointLoad[T]), values, devs, corr, true)
}

// DeflectionAmplificationFixedUniformLoadU is the first-order uncertainty of DeflectionAmplificationFixedUniformLoad.
func DeflectionAmplificationFixedUniformLoadU[T Float](p Measured[T]) (Uncertain[T], error) {
	return runSeamU(deflFixedUnifFn, pPlain(DeflectionAmplificationFixedUniformLoad[T]), p)
}

// DeflectionAmplificationFixedUniformLoadPropagate is the Propagate form with slices and the full gradient.
func DeflectionAmplificationFixedUniformLoadPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSeam(deflFixedUnifFn, pPlain(DeflectionAmplificationFixedUniformLoad[T]), values, devs, corr, true)
}

// DeflectionAmplificationFixedPointLoadU is the first-order uncertainty of DeflectionAmplificationFixedPointLoad.
func DeflectionAmplificationFixedPointLoadU[T Float](p Measured[T]) (Uncertain[T], error) {
	return runSeamU(deflFixedPtFn, pPlain(DeflectionAmplificationFixedPointLoad[T]), p)
}

// DeflectionAmplificationFixedPointLoadPropagate is the Propagate form with slices and the full gradient.
func DeflectionAmplificationFixedPointLoadPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSeam(deflFixedPtFn, pPlain(DeflectionAmplificationFixedPointLoad[T]), values, devs, corr, true)
}

// ---- amplification_end_moments ----

var amplEndMomentsFn = &seamFn{
	names: []string{"p", "beta"},
	plain: func(v []float64) (float64, error) { return AmplificationEndMoments(v[0], v[1]) },
	body: func(c *covariance, v, u []float64, value float64, full bool) (Propagated[float64], error) {
		pf, bf := v[0], v[1]
		noSlope := "beta: the end-moment branch has no finite slope at p = 0"
		inputs := []Measured[float64]{{pf, u[0]}, {bf, u[1]}}
		rng := rangeWarning(inputs, []string{"p", "beta"}, []rangeLimit{{0, 1, true}, {-1, 1, false}})
		cc := cosD(zp(pf, kP))
		g := bf - (2.0*cc.v*cc.v - 1.0)
		q := math.Acos(bf) / math.Pi
		seamP := q * q
		gg := []float64{-4.0 * cc.v * cc.d, 1.0}
		if seamP < 1.0 && c.nearSeam(g, gg) {
			active, ok := endMomentsGradient(pf, bf)
			if !ok {
				return unavailableF64(noSlope), nil
			}
			step := 0.0
			if seamP > 0.0 {
				step = math.Abs(endMomentsActive(dCon(seamP), dCon(bf)).v - 1.0)
			}
			reach := 0.0
			if gg[0] != 0.0 {
				reach = 2.0 * c.deviation(gg) / math.Abs(gg[0])
			}
			window := 0.0
			for _, x := range []float64{pf - reach, pf + reach} {
				if x > 0.0 && x < 1.0 {
					cq := cosD(zp(x, kP)).v
					if bf-(2.0*cq*cq-1.0) > 0.0 {
						window = math.Max(window, math.Abs(endMomentsActive(dCon(x), dCon(bf)).v-1.0))
					}
				}
			}
			return seamF64(c, value, [][]float64{active, {0, 0}}, step, window, "beta", full), nil
		}
		grad := []float64{0, 0}
		if g > 0.0 {
			a, ok := endMomentsGradient(pf, bf)
			if !ok {
				return unavailableF64(noSlope), nil
			}
			grad = a
		}
		return finishF64(c, value, grad, rng, full)
	},
}

func amplEndMomentsPlain[T Float](v []T) (T, error) { return AmplificationEndMoments(v[0], v[1]) }

// AmplificationEndMomentsU is the first-order uncertainty of AmplificationEndMoments.
// Near the seam beta = cos(2u) it gives the near_limit warning for beta.
func AmplificationEndMomentsU[T Float](p, beta Measured[T]) (Uncertain[T], error) {
	return runSeamU(amplEndMomentsFn, amplEndMomentsPlain[T], p, beta)
}

// AmplificationEndMomentsPropagate is the Propagate form with slices and the full gradient.
func AmplificationEndMomentsPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSeam(amplEndMomentsFn, amplEndMomentsPlain[T], values, devs, corr, true)
}
