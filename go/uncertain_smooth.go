package stability

import (
	"fmt"
	"math"
)

// This file holds the uncertainty forms of the plain functions that have no
// formula seam. Each function has a U form (one Measured per numeric input, in
// plain-call order, exact inputs add no variance) and a Propagate form (values
// and standard deviations as slices, an optional correlation matrix, and the
// full gradient including exact inputs). The nominal value has the bits of the
// plain call; derivatives and covariance use float64 arithmetic and are rounded
// once to T.

// smoothFn describes one function: its input names, the float64 plain call, the
// analytic gradient and the warning rule.
type smoothFn struct {
	names []string
	plain func(v []float64) (float64, error)
	grad  func(v []float64, y float64) []float64
	warn  func(v, u []float64) *Warning
}

func runSmooth[T Float](f *smoothFn, plain func(v []T) (T, error), values, devs []T, corr [][]T, full bool) (Propagated[T], error) {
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
	y, err := f.plain(v)
	if err != nil {
		return Propagated[T]{}, err
	}
	return finish(c, value, f.grad(v, y), f.warn(v, u), full)
}

func runSmoothU[T Float](f *smoothFn, plain func(v []T) (T, error), in ...Measured[T]) (Uncertain[T], error) {
	values, devs := make([]T, len(in)), make([]T, len(in))
	for i, m := range in {
		values[i], devs[i] = m.Value, m.StdDev
	}
	p, err := runSmooth(f, plain, values, devs, nil, false)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return p.Uncertain, nil
}

// warnPositive warns for the first listed input whose two-deviation interval reaches zero.
func warnPositive(v, u []float64, names []string, idx ...int) *Warning {
	for _, i := range idx {
		if u[i] > 0 && v[i]-2*u[i] <= 0 {
			return warningFor(names[i])
		}
	}
	return nil
}

// warnRange warns when an input with a deviation leaves [low, high] within two deviations.
func warnRange(v, u float64, name string, low, high float64) *Warning {
	if u > 0 && (v-2*u < low || v+2*u > high) {
		return warningFor(name)
	}
	return nil
}

func firstWarning(ws ...*Warning) *Warning {
	for _, w := range ws {
		if w != nil {
			return w
		}
	}
	return nil
}

var piSquared = math.Pi * math.Pi

var eulerLoadFn = &smoothFn{
	names: []string{"e", "i", "l_eff"},
	plain: func(v []float64) (float64, error) { return EulerLoad(v[0], v[1], v[2]) },
	grad: func(v []float64, y float64) []float64 {
		return []float64{y / v[0], y / v[1], -2.0 * y / v[2]}
	},
	warn: func(v, u []float64) *Warning { return warnPositive(v, u, []string{"e", "i", "l_eff"}, 0, 1, 2) },
}

func eulerLoadPlain[T Float](v []T) (T, error) { return EulerLoad(v[0], v[1], v[2]) }

// EulerLoadU is the first-order uncertainty of EulerLoad; the inputs follow the
// plain argument order. A two-deviation interval reaching zero warns with the input name.
func EulerLoadU[T Float](e, i, lEff Measured[T]) (Uncertain[T], error) {
	return runSmoothU(eulerLoadFn, eulerLoadPlain[T], e, i, lEff)
}

// EulerLoadPropagate is EulerLoadU with slices, an optional correlation matrix
// (nil for independent inputs) and the full gradient.
func EulerLoadPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSmooth(eulerLoadFn, eulerLoadPlain[T], values, devs, corr, true)
}

var eulerStressFn = &smoothFn{
	names: []string{"e", "slenderness"},
	plain: func(v []float64) (float64, error) { return EulerStress(v[0], v[1]) },
	grad: func(v []float64, y float64) []float64 {
		return []float64{y / v[0], -2.0 * y / v[1]}
	},
	warn: func(v, u []float64) *Warning { return warnPositive(v, u, []string{"e", "slenderness"}, 0, 1) },
}

func eulerStressPlain[T Float](v []T) (T, error) { return EulerStress(v[0], v[1]) }

// EulerStressU is the first-order uncertainty of EulerStress.
func EulerStressU[T Float](e, slenderness Measured[T]) (Uncertain[T], error) {
	return runSmoothU(eulerStressFn, eulerStressPlain[T], e, slenderness)
}

// EulerStressPropagate is EulerStressU with slices, a correlation matrix and the full gradient.
func EulerStressPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSmooth(eulerStressFn, eulerStressPlain[T], values, devs, corr, true)
}

var eulerSlendernessFn = &smoothFn{
	names: []string{"e", "stress"},
	plain: func(v []float64) (float64, error) { return EulerSlenderness(v[0], v[1]) },
	grad: func(v []float64, y float64) []float64 {
		return []float64{y / (2.0 * v[0]), -y / (2.0 * v[1])}
	},
	warn: func(v, u []float64) *Warning { return warnPositive(v, u, []string{"e", "stress"}, 0, 1) },
}

func eulerSlendernessPlain[T Float](v []T) (T, error) { return EulerSlenderness(v[0], v[1]) }

// EulerSlendernessU is the first-order uncertainty of EulerSlenderness.
func EulerSlendernessU[T Float](e, stress Measured[T]) (Uncertain[T], error) {
	return runSmoothU(eulerSlendernessFn, eulerSlendernessPlain[T], e, stress)
}

// EulerSlendernessPropagate is EulerSlendernessU with slices, a correlation matrix and the full gradient.
func EulerSlendernessPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSmooth(eulerSlendernessFn, eulerSlendernessPlain[T], values, devs, corr, true)
}

var rankineStressFn = &smoothFn{
	names: []string{"yield_stress", "e", "slenderness"},
	plain: func(v []float64) (float64, error) { return RankineStress(v[0], v[1], v[2]) },
	grad: func(v []float64, _ float64) []float64 {
		sy, e, l := v[0], v[1], v[2]
		d := 1.0 + sy*l*l/(piSquared*e)
		d2 := d * d
		return []float64{
			1.0 / d2,
			sy * sy * l * l / (piSquared * e * e * d2),
			-2.0 * sy * sy * l / (piSquared * e * d2),
		}
	},
	warn: func(v, u []float64) *Warning {
		return firstWarning(
			warnPositive(v, u, []string{"yield_stress", "e", "slenderness"}, 0, 1),
			warnRange(v[2], u[2], "slenderness", 0, math.Inf(1)),
		)
	},
}

func rankineStressPlain[T Float](v []T) (T, error) { return RankineStress(v[0], v[1], v[2]) }

// RankineStressU is the first-order uncertainty of RankineStress.
func RankineStressU[T Float](yieldStress, e, slenderness Measured[T]) (Uncertain[T], error) {
	return runSmoothU(rankineStressFn, rankineStressPlain[T], yieldStress, e, slenderness)
}

// RankineStressPropagate is RankineStressU with slices, a correlation matrix and the full gradient.
func RankineStressPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSmooth(rankineStressFn, rankineStressPlain[T], values, devs, corr, true)
}

// ltbWarn warns for the positive inputs, then for the warping constant (index 4),
// which may be zero but not negative.
func ltbWarn(names []string) func(v, u []float64) *Warning {
	idx := []int{}
	for i := range names {
		if i != 4 {
			idx = append(idx, i)
		}
	}
	return func(v, u []float64) *Warning {
		return firstWarning(warnPositive(v, u, names, idx...), warnRange(v[4], u[4], names[4], 0, math.Inf(1)))
	}
}

var ltbMomentNames = []string{"e", "g", "iy", "j", "cw", "l", "k", "kw"}

var ltbMomentFn = &smoothFn{
	names: ltbMomentNames,
	plain: func(v []float64) (float64, error) { return LtbMoment(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7]) },
	grad: func(v []float64, m float64) []float64 {
		e, g, iy, j, cw, l, k, kw := v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7]
		qw2 := (math.Pi / (kw * l)) * (math.Pi / (kw * l))
		a := g*j + qw2*e*cw
		ecq := e * cw * qw2 / a
		return []float64{
			m * (0.5/e + 0.5*qw2*cw/a),
			m * 0.5 * j / a,
			m * 0.5 / iy,
			m * 0.5 * g / a,
			m * 0.5 * qw2 * e / a,
			m * (-1.0/l - ecq/l),
			-m / k,
			-m * ecq / kw,
		}
	},
	warn: ltbWarn(ltbMomentNames),
}

func ltbMomentPlain[T Float](v []T) (T, error) {
	return LtbMoment(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
}

// LtbMomentU is the first-order uncertainty of LtbMoment.
func LtbMomentU[T Float](e, g, iy, j, cw, l, k, kw Measured[T]) (Uncertain[T], error) {
	return runSmoothU(ltbMomentFn, ltbMomentPlain[T], e, g, iy, j, cw, l, k, kw)
}

// LtbMomentPropagate is LtbMomentU with slices, a correlation matrix and the full gradient.
func LtbMomentPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSmooth(ltbMomentFn, ltbMomentPlain[T], values, devs, corr, true)
}

var ltbLengthNames = []string{"e", "g", "iy", "j", "cw", "m"}

var ltbLengthFn = &smoothFn{
	names: ltbLengthNames,
	plain: func(v []float64) (float64, error) { return LtbLength(v[0], v[1], v[2], v[3], v[4], v[5]) },
	grad: func(v []float64, length float64) []float64 {
		e, g, iy, j, cw, m := v[0], v[1], v[2], v[3], v[4], v[5]
		c := cw / iy
		gj := g * j
		d := math.Sqrt(gj*gj + 4.0*m*m*c)
		p := (gj + d) / 2
		// d(ln P) for a change of gj, m and c; d^2 = gj^2 + 4 m^2 c.
		lp := func(dgj, dm, dc float64) float64 {
			dd := (gj*dgj + 4.0*m*c*dm + 2.0*m*m*dc) / d
			return (dgj + dd) / 2 / p
		}
		return []float64{
			length * 0.5 / e,
			length * 0.5 * lp(j, 0, 0),
			length * (0.5/iy + 0.5*lp(0, 0, -cw/(iy*iy))),
			length * 0.5 * lp(g, 0, 0),
			length * 0.5 * lp(0, 0, 1.0/iy),
			length * (-1.0/m + 0.5*lp(0, 1, 0)),
		}
	},
	warn: ltbWarn(ltbLengthNames),
}

func ltbLengthPlain[T Float](v []T) (T, error) { return LtbLength(v[0], v[1], v[2], v[3], v[4], v[5]) }

// LtbLengthU is the first-order uncertainty of LtbLength.
func LtbLengthU[T Float](e, g, iy, j, cw, m Measured[T]) (Uncertain[T], error) {
	return runSmoothU(ltbLengthFn, ltbLengthPlain[T], e, g, iy, j, cw, m)
}

// LtbLengthPropagate is LtbLengthU with slices, a correlation matrix and the full gradient.
func LtbLengthPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSmooth(ltbLengthFn, ltbLengthPlain[T], values, devs, corr, true)
}

var plateCriticalStressFn = &smoothFn{
	names: []string{"k", "e", "nu", "t", "b"},
	plain: func(v []float64) (float64, error) { return PlateCriticalStress(v[0], v[1], v[2], v[3], v[4]) },
	grad: func(v []float64, s float64) []float64 {
		k, e, nu, t, b := v[0], v[1], v[2], v[3], v[4]
		return []float64{s / k, s / e, s * 2.0 * nu / (1.0 - nu*nu), 2.0 * s / t, -2.0 * s / b}
	},
	warn: func(v, u []float64) *Warning {
		return firstWarning(
			warnPositive(v, u, []string{"k", "e", "nu", "t", "b"}, 0, 1, 3, 4),
			warnRange(v[2], u[2], "nu", -0.999_999_999_999_999_9, 0.5),
		)
	},
}

func plateCriticalStressPlain[T Float](v []T) (T, error) {
	return PlateCriticalStress(v[0], v[1], v[2], v[3], v[4])
}

// PlateCriticalStressU is the first-order uncertainty of PlateCriticalStress.
func PlateCriticalStressU[T Float](k, e, nu, t, b Measured[T]) (Uncertain[T], error) {
	return runSmoothU(plateCriticalStressFn, plateCriticalStressPlain[T], k, e, nu, t, b)
}

// PlateCriticalStressPropagate is PlateCriticalStressU with slices, a correlation matrix and the full gradient.
func PlateCriticalStressPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSmooth(plateCriticalStressFn, plateCriticalStressPlain[T], values, devs, corr, true)
}

var torsionalLoadFn = &smoothFn{
	names: []string{"e", "g", "j", "cw", "l_z", "r0"},
	plain: func(v []float64) (float64, error) { return TorsionalLoad(v[0], v[1], v[2], v[3], v[4], v[5]) },
	grad: func(v []float64, p float64) []float64 {
		e, g, j, cw, lz, r0 := v[0], v[1], v[2], v[3], v[4], v[5]
		q2 := (math.Pi / lz) * (math.Pi / lz)
		r2 := r0 * r0
		return []float64{q2 * cw / r2, j / r2, g / r2, q2 * e / r2, -2.0 * q2 * e * cw / (lz * r2), -2.0 * p / r0}
	},
	warn: func(v, u []float64) *Warning {
		return firstWarning(
			warnPositive(v, u, []string{"e", "g", "j", "cw", "l_z", "r0"}, 0, 1, 2, 4, 5),
			warnRange(v[3], u[3], "cw", 0, math.Inf(1)),
		)
	},
}

func torsionalLoadPlain[T Float](v []T) (T, error) {
	return TorsionalLoad(v[0], v[1], v[2], v[3], v[4], v[5])
}

// TorsionalLoadU is the first-order uncertainty of TorsionalLoad.
func TorsionalLoadU[T Float](e, g, j, cw, lz, r0 Measured[T]) (Uncertain[T], error) {
	return runSmoothU(torsionalLoadFn, torsionalLoadPlain[T], e, g, j, cw, lz, r0)
}

// TorsionalLoadPropagate is TorsionalLoadU with slices, a correlation matrix and the full gradient.
func TorsionalLoadPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSmooth(torsionalLoadFn, torsionalLoadPlain[T], values, devs, corr, true)
}
