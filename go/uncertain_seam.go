package stability

import (
	"fmt"
	"math"
)

// This file holds the uncertainty forms of the plain functions with formula
// seams. The nominal value has the plain bits; the derivatives, the branch
// deciding quantities and the seam steps use float64 arithmetic and are rounded
// once to T. Jump outputs hold NaN and an *UnavailableError in Err.

// seamFn describes one single-output function with seams: its input names, the
// float64 plain call and the body that builds the result from the covariance.
type seamFn struct {
	names []string
	plain func(v []float64) (float64, error)
	body  func(c *covariance, v, u []float64, value float64, full bool) (Propagated[float64], error)
}

// runSeam runs a single-output seam function. The nominal value comes from the
// plain call in T; the body works in float64 and the result is rounded once.
func runSeam[T Float](f *seamFn, plain func(v []T) (T, error), values, devs []T, corr [][]T, full bool) (Propagated[T], error) {
	n := len(f.names)
	if len(values) != n || len(devs) != n {
		return Propagated[T]{}, &InvalidInputError{Name: "values", Reason: fmt.Sprintf("need %d values and %d standard deviations", n, n)}
	}
	c, err := newCovariance(devs, corr, f.names)
	if err != nil {
		return Propagated[T]{}, err
	}
	value, err := plain(values)
	if err != nil {
		return Propagated[T]{}, err
	}
	v, u := make([]float64, n), make([]float64, n)
	for i := range values {
		v[i], u[i] = float64(values[i]), float64(devs[i])
	}
	if _, err := f.plain(v); err != nil {
		return Propagated[T]{}, err
	}
	p, err := f.body(c, v, u, float64(value), full)
	if err != nil {
		return Propagated[T]{}, err
	}
	if p.Err != nil {
		return Propagated[T]{}, p.Err
	}
	out := Propagated[T]{Uncertain: Uncertain[T]{Value: value, StdDev: T(p.StdDev), Warning: p.Warning, Err: p.Err}}
	if p.Err != nil {
		out.Value, out.StdDev = T(math.NaN()), T(math.NaN())
		return out, nil
	}
	out.Gradient = make([]T, len(p.Gradient))
	for i, g := range p.Gradient {
		out.Gradient[i] = T(g)
	}
	return out, nil
}

func runSeamU[T Float](f *seamFn, plain func(v []T) (T, error), in ...Measured[T]) (Uncertain[T], error) {
	values, devs := make([]T, len(in)), make([]T, len(in))
	for i, m := range in {
		values[i], devs[i] = m.Value, m.StdDev
	}
	p, err := runSeam(f, plain, values, devs, nil, false)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return p.Uncertain, nil
}

// finishF64 is finish in float64: the result is rounded once to T by runSeam.
func finishF64(c *covariance, value float64, gradient []float64, w *Warning, full bool) (Propagated[float64], error) {
	return finish(c, value, gradient, w, full)
}

func unavailableF64(reason string) Propagated[float64] {
	return Propagated[float64]{Uncertain: unavailable[float64](reason)}
}

func positiveWarningF64(v, u []float64, names []string, idx ...int) *Warning {
	return warnPositive(v, u, names, idx...)
}

// seamF64 is seamResult for float64 values; a jump gives an unavailable output.
func seamF64(c *covariance, value float64, sides [][]float64, step, window float64, seam string, full bool) Propagated[float64] {
	return seamResult(c, value, sides, step, window, seam, full)
}

// ---- johnson_transition ----

var johnsonTransitionFn = &seamFn{
	names: []string{"yield_stress", "e"},
	plain: func(v []float64) (float64, error) { return JohnsonTransition(v[0], v[1]) },
	body: func(c *covariance, v, u []float64, value float64, full bool) (Propagated[float64], error) {
		lt := math.Pi * math.Sqrt(2.0*v[1]/v[0])
		return finishF64(c, value, []float64{-lt / (2.0 * v[0]), lt / (2.0 * v[1])},
			warnPositive(v, u, []string{"yield_stress", "e"}, 0, 1), full)
	},
}

func johnsonTransitionPlain[T Float](v []T) (T, error) { return JohnsonTransition(v[0], v[1]) }

// JohnsonTransitionU is the first-order uncertainty of JohnsonTransition.
func JohnsonTransitionU[T Float](yieldStress, e Measured[T]) (Uncertain[T], error) {
	return runSeamU(johnsonTransitionFn, johnsonTransitionPlain[T], yieldStress, e)
}

// JohnsonTransitionPropagate is JohnsonTransitionU with slices, a correlation matrix and the full gradient.
func JohnsonTransitionPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSeam(johnsonTransitionFn, johnsonTransitionPlain[T], values, devs, corr, true)
}

// ---- johnson_stress ----

var johnsonStressFn = &seamFn{
	names: []string{"yield_stress", "e", "slenderness"},
	plain: func(v []float64) (float64, error) { return JohnsonStress(v[0], v[1], v[2]) },
	body: func(c *covariance, v, u []float64, value float64, full bool) (Propagated[float64], error) {
		sy, e, l := v[0], v[1], v[2]
		lt := math.Pi * math.Sqrt(2.0*e/sy)
		parabola := []float64{
			1.0 - sy*l*l/(2.0*piSquared*e),
			sy * sy * l * l / (4.0 * piSquared * e * e),
			-sy * sy * l / (2.0 * piSquared * e),
		}
		euler := []float64{0.0, piSquared / (l * l), -2.0 * piSquared * e / (l * l * l)}
		warning := firstWarning(
			warnPositive(v, u, []string{"yield_stress", "e"}, 0, 1),
			warnRange(l, u[2], "slenderness", 0, math.Inf(1)),
		)
		if c.nearSeam(l-lt, []float64{lt / (2.0 * sy), -lt / (2.0 * e), 1.0}) {
			for _, g := range euler {
				if math.IsNaN(g) || math.IsInf(g, 0) {
					return unavailableF64("slenderness: the Euler side has no finite slope at slenderness 0"), nil
				}
			}
			step := math.Abs(sy - sy*sy*lt*lt/(4.0*piSquared*e) - piSquared*e/(lt*lt))
			return seamF64(c, value, [][]float64{parabola, euler}, step, 0, "slenderness", full), nil
		}
		g := euler
		if l <= lt {
			g = parabola
		}
		return finishF64(c, value, g, warning, full)
	},
}

func johnsonStressPlain[T Float](v []T) (T, error) { return JohnsonStress(v[0], v[1], v[2]) }

// JohnsonStressU is the first-order uncertainty of JohnsonStress. Near the
// transition slenderness it gives the near_limit warning.
func JohnsonStressU[T Float](yieldStress, e, slenderness Measured[T]) (Uncertain[T], error) {
	return runSeamU(johnsonStressFn, johnsonStressPlain[T], yieldStress, e, slenderness)
}

// JohnsonStressPropagate is JohnsonStressU with slices, a correlation matrix and the full gradient.
func JohnsonStressPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSeam(johnsonStressFn, johnsonStressPlain[T], values, devs, corr, true)
}

// ---- tangent_modulus ----

var tangentModulusFn = &seamFn{
	names: []string{"e", "sigma_02", "n", "sigma"},
	plain: func(v []float64) (float64, error) { return TangentModulus(v[0], v[1], v[2], v[3]) },
	body: func(c *covariance, v, u []float64, value float64, full bool) (Propagated[float64], error) {
		e, proof, n, stress := v[0], v[1], v[2], v[3]
		warning := firstWarning(
			warnPositive(v, u, []string{"e", "sigma_02"}, 0, 1),
			warnRangeLow(v[2], u[2], "n", 1),
			warnRange(stress, u[3], "sigma", 0, math.Inf(1)),
		)
		var g []float64
		if stress == 0 {
			slope := 0.0
			switch {
			case n < 2.0:
				if u[3] > 0 || full {
					return unavailableF64("sigma: the slope in sigma is infinite at sigma = 0 for n < 2"), nil
				}
			case n == 2.0:
				slope = -e * e * 0.004 / (proof * proof)
			}
			g = []float64{1.0, 0.0, 0.0, slope}
		} else {
			q := stress / proof
			b := 0.002 * n * (e / proof) * math.Pow(q, n-1.0)
			d2 := (1.0 + b) * (1.0 + b)
			g = []float64{
				1.0 / d2,
				e * n * b / (proof * d2),
				-e * b * (1.0/n + math.Log(q)) / d2,
				-e * (n - 1.0) * b / (stress * d2),
			}
		}
		return finishF64(c, value, g, warning, full)
	},
}

// warnRangeLow warns when an input with a deviation falls below low within two deviations.
func warnRangeLow(v, u float64, name string, low float64) *Warning {
	return warnRange(v, u, name, low, math.Inf(1))
}

func tangentModulusPlain[T Float](v []T) (T, error) { return TangentModulus(v[0], v[1], v[2], v[3]) }

// TangentModulusU is the first-order uncertainty of TangentModulus. At sigma 0
// with n below 2 the slope is infinite: the call is unavailable.
func TangentModulusU[T Float](e, sigma02, n, sigma Measured[T]) (Uncertain[T], error) {
	return runSeamU(tangentModulusFn, tangentModulusPlain[T], e, sigma02, n, sigma)
}

// TangentModulusPropagate is TangentModulusU with slices, a correlation matrix and the full gradient.
func TangentModulusPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSeam(tangentModulusFn, tangentModulusPlain[T], values, devs, corr, true)
}
