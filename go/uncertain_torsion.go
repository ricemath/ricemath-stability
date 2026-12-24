package stability

import "math"

// ---- ltb_moment_monosymmetric ----

var ltbMonoNames = []string{"e", "g", "iy", "j", "cw", "beta_x", "l"}

var ltbMonoFn = &seamFn{
	names: ltbMonoNames,
	plain: func(v []float64) (float64, error) {
		return LtbMomentMonosymmetric(v[0], v[1], v[2], v[3], v[4], v[5], v[6])
	},
	body: func(c *covariance, v, u []float64, value float64, full bool) (Propagated[float64], error) {
		e, g, iy, j, cw, beta, l := v[0], v[1], v[2], v[3], v[4], v[5], v[6]
		py := math.Pi * math.Pi * e * iy / (l * l)
		a := 0.5 * beta
		c2 := g * j / py
		cc := cw/iy + c2
		root := math.Sqrt(a*a + cc)
		var f, fa float64
		if a >= 0 {
			f, fa = a+root, (root+a)/root
		} else {
			f, fa = cc/(root-a), cc/(root*(root-a))
		}
		fc := 0.5 / root
		df := func(dpy, da, dc float64) float64 { return f*dpy + py*(fa*da+fc*dc) }
		grad := []float64{
			df(py/e, 0, -c2/e),
			df(0, 0, c2/g),
			df(py/iy, 0, -cw/(iy*iy)-c2/iy),
			df(0, 0, c2/j),
			df(0, 0, 1.0/iy),
			df(0, 0.5, 0),
			df(-2.0*py/l, 0, 2.0*c2/l),
		}
		// beta_x is any finite real: it has no limit to warn about.
		w := []float64{v[0], v[1], v[2], v[3], v[4], 1, v[6]}
		wu := []float64{u[0], u[1], u[2], u[3], u[4], 0, u[6]}
		warning := firstWarning(
			warnPositive(w, wu, ltbMonoNames, 0, 1, 2, 3, 5, 6),
			warnRange(cw, u[4], "cw", 0, math.Inf(1)),
		)
		return finishF64(c, value, grad, warning, full)
	},
}

func ltbMonoPlain[T Float](v []T) (T, error) {
	return LtbMomentMonosymmetric(v[0], v[1], v[2], v[3], v[4], v[5], v[6])
}

// LtbMomentMonosymmetricU is the first-order uncertainty of LtbMomentMonosymmetric.
func LtbMomentMonosymmetricU[T Float](e, g, iy, j, cw, betaX, l Measured[T]) (Uncertain[T], error) {
	return runSeamU(ltbMonoFn, ltbMonoPlain[T], e, g, iy, j, cw, betaX, l)
}

// LtbMomentMonosymmetricPropagate is the Propagate form with slices and the full gradient.
func LtbMomentMonosymmetricPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSeam(ltbMonoFn, ltbMonoPlain[T], values, devs, corr, true)
}

// ---- flexural_torsional_symmetric ----

var flexSymNames = []string{"py", "pz", "h"}

var flexSymFn = &seamFn{
	names: flexSymNames,
	plain: func(v []float64) (float64, error) { return FlexuralTorsionalSymmetric(v[0], v[1], v[2]) },
	body: func(c *covariance, v, u []float64, value float64, full bool) (Propagated[float64], error) {
		py, pz, h := v[0], v[1], v[2]
		warn := firstWarning(warnPositive(v, u, flexSymNames, 0, 1), warnRange(h, u[2], "h", 0, 1))
		cc := 1.0 - h
		d := math.Sqrt((py-pz)*(py-pz) + 4.0*cc*py*pz)
		n := 2.0 * py * pz
		w := py + pz + d
		if cc > 0 {
			da := ((py - pz) + 2.0*cc*pz) / d
			db := ((pz - py) + 2.0*cc*py) / d
			dh := -2.0 * py * pz / d
			return finishF64(c, value, []float64{
				(2.0*pz*w - n*(1.0+da)) / (w * w),
				(2.0*py*w - n*(1.0+db)) / (w * w),
				-n * dh / (w * w),
			}, warn, full)
		}
		// h = 1: the result is min(py, pz), with a corner at py = pz.
		near := math.Float64bits(py) == math.Float64bits(pz) || c.nearSeam(py-pz, []float64{1, -1, 0})
		if near && (u[2] > 0 || full) {
			return unavailableF64("h: the slope in h is infinite at h = 1 where py = pz, and py = pz is within two standard deviations"), nil
		}
		hSlope := 0.0
		if d > 0 {
			hSlope = 2.0 * n * py * pz / (d * w * w)
		}
		own, other := []float64{0, 1, hSlope}, []float64{1, 0, 0}
		if py < pz {
			own, other = []float64{1, 0, hSlope}, []float64{0, 1, 0}
		}
		if near {
			return seamF64(c, value, [][]float64{own, other}, 0, 0, "py", full), nil
		}
		return finishF64(c, value, own, warn, full)
	},
}

func flexSymPlain[T Float](v []T) (T, error) { return FlexuralTorsionalSymmetric(v[0], v[1], v[2]) }

// FlexuralTorsionalSymmetricU is the first-order uncertainty of FlexuralTorsionalSymmetric.
func FlexuralTorsionalSymmetricU[T Float](py, pz, h Measured[T]) (Uncertain[T], error) {
	return runSeamU(flexSymFn, flexSymPlain[T], py, pz, h)
}

// FlexuralTorsionalSymmetricPropagate is the Propagate form with slices and the full gradient.
func FlexuralTorsionalSymmetricPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSeam(flexSymFn, flexSymPlain[T], values, devs, corr, true)
}

// ---- flexural_torsional_load ----

var flexLoadNames = []string{"px", "py", "pz", "x0", "y0", "r0"}

// decoupledMinimum handles x0 = y0 = 0: the result is the smallest of the three loads.
func decoupledMinimum(c *covariance, loads []float64, value float64, warn *Warning, full bool) (Propagated[float64], error) {
	unit := make([][]float64, 3)
	for i := range unit {
		unit[i] = make([]float64, 6)
		unit[i][i] = 1
	}
	own := 0
	for i, x := range loads {
		if math.Float64bits(x) == math.Float64bits(value) {
			own = i
			break
		}
	}
	var other []float64
	widest := 0.0
	for j, row := range unit {
		if j == own {
			continue
		}
		diff := make([]float64, 6)
		for k := range diff {
			diff[k] = row[k] - unit[own][k]
		}
		if c.nearSeam(loads[j]-loads[own], diff) {
			if w := c.deviation(row); other == nil || w > widest {
				widest, other = w, row
			}
		}
	}
	if other != nil {
		return seamF64(c, value, [][]float64{unit[own], other}, 0, 0, "px", full), nil
	}
	return finishF64(c, value, unit[own], warn, full)
}

var flexLoadFn = &seamFn{
	names: flexLoadNames,
	plain: func(v []float64) (float64, error) {
		return FlexuralTorsionalLoad(v[0], v[1], v[2], v[3], v[4], v[5])
	},
	body: func(c *covariance, v, u []float64, p float64, full bool) (Propagated[float64], error) {
		px, py, pz, x0, y0, r0 := v[0], v[1], v[2], v[3], v[4], v[5]
		rho := (x0*x0 + y0*y0) / (r0 * r0)
		rhoU := c.deviation([]float64{0, 0, 0, 2.0 * x0 / (r0 * r0), 2.0 * y0 / (r0 * r0), -2.0 * rho / r0})
		warn := warnPositive([]float64{px, py, pz, r0}, []float64{u[0], u[1], u[2], u[5]}, []string{"px", "py", "pz", "r0"}, 0, 1, 2, 3)
		if warn == nil && rhoU > 0 && rho+2.0*rhoU >= 1.0 {
			warn = warningFor("r0")
		}
		if rho == 0 {
			return decoupledMinimum(c, []float64{px, py, pz}, p, warn, full)
		}
		a, b := x0*x0/(r0*r0), y0*y0/(r0*r0)
		gp := (p-py)*(p-pz) + (p-px)*(p-pz) + (p-px)*(p-py) -
			2.0*p*(a*(p-py)+b*(p-px)) - p*p*(a+b)
		if gp == 0 || math.IsNaN(gp) || math.IsInf(gp, 0) {
			return unavailableF64("px, py, pz: the lowest root is a double root, so the slope has no single value"), nil
		}
		gx := []float64{
			-(p-py)*(p-pz) + b*p*p,
			-(p-px)*(p-pz) + a*p*p,
			-(p - px) * (p - py),
			-p * p * (p - py) * 2.0 * x0 / (r0 * r0),
			-p * p * (p - px) * 2.0 * y0 / (r0 * r0),
			2.0 * p * p * (a*(p-py) + b*(p-px)) / r0,
		}
		for i := range gx {
			gx[i] = -gx[i] / gp
		}
		return finishF64(c, p, gx, warn, full)
	},
}

func flexLoadPlain[T Float](v []T) (T, error) {
	return FlexuralTorsionalLoad(v[0], v[1], v[2], v[3], v[4], v[5])
}

// FlexuralTorsionalLoadU is the first-order uncertainty of FlexuralTorsionalLoad.
func FlexuralTorsionalLoadU[T Float](px, py, pz, x0, y0, r0 Measured[T]) (Uncertain[T], error) {
	return runSeamU(flexLoadFn, flexLoadPlain[T], px, py, pz, x0, y0, r0)
}

// FlexuralTorsionalLoadPropagate is the Propagate form with slices and the full gradient.
func FlexuralTorsionalLoadPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSeam(flexLoadFn, flexLoadPlain[T], values, devs, corr, true)
}
