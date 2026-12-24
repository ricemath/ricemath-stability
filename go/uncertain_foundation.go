package stability

import "math"

// This file holds the uncertainty forms with more than one output: the
// critical load and the half-wave number of an elastic foundation. Each output
// is available separately; Available reports a call with no available output.

// FoundationUncertain holds the load and the half-wave number. An output with a
// non-nil Err is unavailable and has NaN value and standard deviation.
type FoundationUncertain[T Float] struct {
	Load, Mode Uncertain[T]
}

// FoundationPropagated holds both outputs with their gradients in [e, i, l, k_f] order.
type FoundationPropagated[T Float] struct {
	Load, Mode Propagated[T]
}

var foundationNames = []string{"e", "i", "l", "k_f"}

// EulerLoadFoundationPropagate computes both outputs of EulerLoadFoundation
// with the full gradients. Near a mode crossing the load uses the largest
// full-side gradient and warns, and the mode is unavailable (Err set). The
// error is an *UnavailableError only when no output is available.
func EulerLoadFoundationPropagate[T Float](values, devs []T, corr [][]T) (FoundationPropagated[T], error) {
	return foundation(values, devs, corr, true)
}

// EulerLoadFoundationU is the first-order uncertainty of both outputs of
// EulerLoadFoundation, one Measured per input in plain-call order.
func EulerLoadFoundationU[T Float](e, i, l, kf Measured[T]) (FoundationUncertain[T], error) {
	in := []Measured[T]{e, i, l, kf}
	values, devs := make([]T, 4), make([]T, 4)
	exact := true
	for k, m := range in {
		values[k], devs[k] = m.Value, m.StdDev
		exact = exact && m.StdDev == 0
	}
	if exact {
		out, err := EulerLoadFoundation(values[0], values[1], values[2], values[3])
		if err != nil {
			return FoundationUncertain[T]{}, err
		}
		return FoundationUncertain[T]{Load: Uncertain[T]{Value: out[0]}, Mode: Uncertain[T]{Value: out[1]}}, nil
	}
	p, err := foundation(values, devs, nil, false)
	if err != nil {
		return FoundationUncertain[T]{}, err
	}
	return FoundationUncertain[T]{Load: p.Load.Uncertain, Mode: p.Mode.Uncertain}, nil
}

func foundationModeRange(lower, upper float64) (float64, float64) {
	lowMode := math.Floor(lower) + 1.0
	if lower <= math.Floor(lower) {
		lowMode = math.Max(lower, 1)
	}
	return lowMode, math.Max(math.Floor(upper)+1.0, 1)
}

func foundationOutputs[T Float](c *covariance, load, mode T, gradient []float64, notice *Warning, crossing, full bool) (FoundationPropagated[T], error) {
	lp, err := finish(c, load, gradient, notice, true)
	if err != nil {
		return FoundationPropagated[T]{}, err
	}
	if !full {
		lp.Gradient = nil
	}
	out := FoundationPropagated[T]{Load: lp}
	if crossing {
		out.Mode = Propagated[T]{Uncertain: unavailable[T]("k_f mode crossing has a discontinuous half-wave number")}
	} else {
		mp, err := finish(c, mode, []float64{0, 0, 0, 0}, notice, true)
		if err != nil {
			return FoundationPropagated[T]{}, err
		}
		if !full {
			mp.Gradient = nil
		}
		out.Mode = mp
	}
	return out, nil
}

func foundation[T Float](values, devs []T, corr [][]T, full bool) (FoundationPropagated[T], error) {
	if len(values) != 4 || len(devs) != 4 {
		return FoundationPropagated[T]{}, &InvalidInputError{Name: "values", Reason: "need 4 values and 4 standard deviations"}
	}
	c, err := newCovariance(devs, corr, foundationNames)
	if err != nil {
		return FoundationPropagated[T]{}, err
	}
	plain, err := EulerLoadFoundation(values[0], values[1], values[2], values[3])
	if err != nil {
		return FoundationPropagated[T]{}, err
	}
	load, mode := plain[0], plain[1]
	e, i, l, kf := float64(values[0]), float64(values[1]), float64(values[2]), float64(values[3])
	pi2 := math.Pi * math.Pi
	scale := (l * l / pi2) * (l * l / pi2) / (e * i)
	z := kf * scale
	dz := []float64{-z / e, -z / i, 4.0 * z / l, scale}
	uz := c.deviation(dz)
	boundary := func(z float64) float64 { return (math.Sqrt(1.0+4.0*math.Sqrt(math.Max(z, 0))) - 1.0) * 0.5 }
	const eps = 2.220446049250313e-16
	radius := 2.0*uz + 16.0*eps*z
	lower, upper := boundary(z-radius), boundary(z+radius)
	lowMode, highMode := foundationModeRange(lower, upper)
	gradientAt := func(m float64) []float64 {
		q2 := pi2 * m * m / (l * l)
		base := q2 * e * i
		support := kf / q2
		return []float64{q2 * i, q2 * e, 2.0 * (support - base) / l, 1.0 / q2}
	}
	gradient := gradientAt(float64(mode))
	inputs := make([]Measured[T], 4)
	for k := range inputs {
		inputs[k] = Measured[T]{values[k], devs[k]}
	}
	notice := positiveWarning(inputs, foundationNames)
	crossing := lowMode < highMode
	if crossing {
		left, right := gradientAt(lowMode), gradientAt(highMode)
		gradient = right
		if c.deviation(left) >= c.deviation(right) {
			gradient = left
		}
		notice = warningFor("k_f mode crossing")
	}
	out, err := foundationOutputs(c, load, mode, gradient, notice, crossing, full)
	if err != nil {
		return FoundationPropagated[T]{}, err
	}
	if _, err := Available(out.Load.Uncertain, out.Mode.Uncertain); err != nil {
		return FoundationPropagated[T]{}, err
	}
	return out, nil
}

// ---- stepped_column_factor ----

var steppedNames = []string{"e", "i1", "l1", "n1", "i2", "l2", "n2"}

var steppedFn = &seamFn{
	names: steppedNames,
	plain: func(v []float64) (float64, error) {
		return SteppedColumnFactor(v[0], v[1], v[2], v[3], v[4], v[5], v[6])
	},
	body: func(c *covariance, v, u []float64, value float64, full bool) (Propagated[float64], error) {
		e, i1, l1, n1, i2, l2, n2 := v[0], v[1], v[2], v[3], v[4], v[5], v[6]
		y, err := SteppedColumnFactor(e, i1, l1, n1, i2, l2, n2)
		if err != nil {
			return Propagated[float64]{}, err
		}
		a := math.Sqrt(y*n1/(e*i1)) * l1
		b := math.Sqrt(y*n2/(e*i2)) * l2
		wa := a / (math.Sin(a) * math.Cos(a))
		wb := b / (math.Sin(b) * math.Cos(b))
		scale := -y / (wa + wb)
		grad := []float64{
			scale * -(wa + wb) / e,
			scale * -(wa + 1.0) / i1,
			scale * 2.0 * wa / l1,
			scale * (wa - 1.0) / n1,
			scale * (1.0 - wb) / i2,
			scale * 2.0 * wb / l2,
			scale * (wb + 1.0) / n2,
		}
		return finishF64(c, value, grad, warnPositive(v, u, steppedNames, 0, 1, 2, 3, 4, 5, 6), full)
	},
}

func steppedPlain[T Float](v []T) (T, error) {
	return SteppedColumnFactor(v[0], v[1], v[2], v[3], v[4], v[5], v[6])
}

// SteppedColumnFactorU is the first-order uncertainty of SteppedColumnFactor.
func SteppedColumnFactorU[T Float](e, i1, l1, n1, i2, l2, n2 Measured[T]) (Uncertain[T], error) {
	return runSeamU(steppedFn, steppedPlain[T], e, i1, l1, n1, i2, l2, n2)
}

// SteppedColumnFactorPropagate is the Propagate form with slices and the full gradient.
func SteppedColumnFactorPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSeam(steppedFn, steppedPlain[T], values, devs, corr, true)
}
