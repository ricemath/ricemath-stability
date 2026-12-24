package stability

import (
	"fmt"
	"math"
)

// This file holds the uncertainty forms of the alignment chart functions. The
// effective length factors are roots, so their gradients are implicit slopes
// of the chart equations, evaluated in float64 at the float64 root.

var (
	gNames     = []string{"ga", "gb"}
	gForKNames = []string{"k", "gb"}
)

// kSlopes turns the partial derivatives of the residual into dk/dga, dk/dgb.
func kSlopes(x, rX float64, rG [2]float64) ([]float64, error) {
	if !(rX != 0 && !math.IsInf(rX, 0) && !math.IsNaN(rX)) {
		return nil, &UnavailableError{Reason: errNoSlope}
	}
	return []float64{math.Pi / (x * x) * rG[0] / rX, math.Pi / (x * x) * rG[1] / rX}, nil
}

func positiveInputsWarning(v, u []float64, names []string) *Warning {
	for i := range v {
		if u[i] > 0 && v[i]-2.0*u[i] <= 0 {
			return warningFor(names[i])
		}
	}
	return nil
}

// outputBoundaryWarning warns when the output value reaches 0 inside two standard deviations.
func outputBoundaryWarning(value float64, g, u []float64, names []string, c *covariance) *Warning {
	sd := c.deviation(g)
	if sd > 0 && value-2.0*sd <= 0 {
		top, name := 0.0, names[0]
		for i := range g {
			if t := math.Abs(g[i] * u[i]); t > top {
				top, name = t, names[i]
			}
		}
		return warningFor(name)
	}
	return nil
}

// ---- k_braced ----

var kBracedFn = &seamFn{
	names: gNames,
	plain: func(v []float64) (float64, error) { return KBraced(v[0], v[1]) },
	body: func(c *covariance, v, u []float64, value float64, full bool) (Propagated[float64], error) {
		ga, gb := v[0], v[1]
		k, err := KBraced(ga, gb)
		if err != nil {
			return Propagated[float64]{}, err
		}
		x := math.Pi / k
		s, cs := math.Sin(x), math.Cos(x)
		a, b := ga*gb*0.25, (ga+gb)/2
		rX := a*(3.0*x*x*s+x*x*x*cs) + b*(s-x*cs+x*x*s) + s - x*cs
		rA, rB := x*x*x*s, x*s-x*x*cs
		g, err := kSlopes(x, rX, [2]float64{rA*gb*0.25 + rB*0.5, rA*ga*0.25 + rB*0.5})
		if err != nil {
			return Propagated[float64]{}, err
		}
		return finishF64(c, value, g, positiveInputsWarning(v, u, gNames), full)
	},
}

func kBracedPlain[T Float](v []T) (T, error) { return KBraced(v[0], v[1]) }

// KBracedU is the first-order uncertainty of KBraced.
func KBracedU[T Float](ga, gb Measured[T]) (Uncertain[T], error) {
	return runSeamU(kBracedFn, kBracedPlain[T], ga, gb)
}

// KBracedPropagate is KBracedU with slices, a correlation matrix and the full gradient.
func KBracedPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSeam(kBracedFn, kBracedPlain[T], values, devs, corr, true)
}

// ---- k_sway ----

var kSwayFn = &seamFn{
	names: gNames,
	plain: func(v []float64) (float64, error) { return KSway(v[0], v[1]) },
	body: func(c *covariance, v, u []float64, value float64, full bool) (Propagated[float64], error) {
		ga, gb := v[0], v[1]
		k, err := KSway(ga, gb)
		if err != nil {
			return Propagated[float64]{}, err
		}
		x := math.Pi / k
		s, cs := math.Sin(x), math.Cos(x)
		prod, sum := ga*gb, ga+gb
		sc := s / x
		var scX float64
		if x < 1e-3 {
			scX = -x/3.0 + x*x*x/30.0
		} else {
			scX = (x*cs - s) / (x * x)
		}
		rX := 2.0*prod*x*sc + (prod*x*x-36.0)*scX + 6.0*sum*s
		rProd, rSum := x*s, -6.0*cs
		g, err := kSlopes(x, rX, [2]float64{rProd*gb + rSum, rProd*ga + rSum})
		if err != nil {
			return Propagated[float64]{}, err
		}
		return finishF64(c, value, g, positiveInputsWarning(v, u, gNames), full)
	},
}

func kSwayPlain[T Float](v []T) (T, error) { return KSway(v[0], v[1]) }

// KSwayU is the first-order uncertainty of KSway.
func KSwayU[T Float](ga, gb Measured[T]) (Uncertain[T], error) {
	return runSeamU(kSwayFn, kSwayPlain[T], ga, gb)
}

// KSwayPropagate is KSwayU with slices, a correlation matrix and the full gradient.
func KSwayPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSeam(kSwayFn, kSwayPlain[T], values, devs, corr, true)
}

// ---- g_for_k_braced ----

var gForKBracedFn = &seamFn{
	names: gForKNames,
	plain: func(v []float64) (float64, error) { return GForKBraced(v[0], v[1]) },
	body: func(c *covariance, v, u []float64, value float64, full bool) (Propagated[float64], error) {
		kv, gb := v[0], v[1]
		ga, err := GForKBraced(kv, gb)
		if err != nil {
			return Propagated[float64]{}, err
		}
		x := math.Pi / kv
		s, cs := math.Sin(x), math.Cos(x)
		ct := x * cs / s
		oneCt := 1.0 - ct
		oneCtX := -(cs/s - x/(s*s))
		t := math.Tan(x * 0.5)
		sec2 := 1.0 + t*t
		den := gb*0.25*x*x + 0.5*oneCt
		numX := -2.0*(0.5*x*sec2-t)/(x*x) - gb*0.5*oneCtX
		denX := gb*0.5*x + 0.5*oneCtX
		gaK := (numX - ga*denX) / den * (-x / kv)
		gaGb := (-0.5*oneCt - ga*0.25*x*x) / den
		g := []float64{gaK, gaGb}
		var warning *Warning
		if u[0] > 0 && (kv-2.0*u[0] <= 0.5 || kv+2.0*u[0] >= 1.0) {
			warning = warningFor("k")
		} else {
			warning = positiveInputsWarning([]float64{gb}, []float64{u[1]}, []string{"gb"})
		}
		if warning == nil {
			warning = outputBoundaryWarning(ga, g, u, gForKNames, c)
		}
		return finishF64(c, value, g, warning, full)
	},
}

func gForKBracedPlain[T Float](v []T) (T, error) { return GForKBraced(v[0], v[1]) }

// GForKBracedU is the first-order uncertainty of GForKBraced.
func GForKBracedU[T Float](k, gb Measured[T]) (Uncertain[T], error) {
	return runSeamU(gForKBracedFn, gForKBracedPlain[T], k, gb)
}

// GForKBracedPropagate is GForKBracedU with slices, a correlation matrix and the full gradient.
func GForKBracedPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSeam(gForKBracedFn, gForKBracedPlain[T], values, devs, corr, true)
}

// ---- g_for_k_sway ----

var gForKSwayFn = &seamFn{
	names: gForKNames,
	plain: func(v []float64) (float64, error) { return GForKSway(v[0], v[1]) },
	body: func(c *covariance, v, u []float64, value float64, full bool) (Propagated[float64], error) {
		kv, gb := v[0], v[1]
		ga, err := GForKSway(kv, gb)
		if err != nil {
			return Propagated[float64]{}, err
		}
		x := math.Pi / kv
		s, cs := math.Sin(x), math.Cos(x)
		ct := x * cs / s
		ctX := cs/s - x/(s*s)
		den := gb*x*x - 6.0*ct
		gaX := (6.0*gb*ctX - ga*(2.0*gb*x-6.0*ctX)) / den
		g := []float64{gaX * (-x / kv), (6.0*ct - ga*x*x) / den}
		var warning *Warning
		if u[0] > 0 && kv-2.0*u[0] <= 1.0 {
			warning = warningFor("k")
		} else {
			warning = positiveInputsWarning([]float64{gb}, []float64{u[1]}, []string{"gb"})
		}
		if warning == nil {
			warning = outputBoundaryWarning(ga, g, u, gForKNames, c)
		}
		return finishF64(c, value, g, warning, full)
	},
}

func gForKSwayPlain[T Float](v []T) (T, error) { return GForKSway(v[0], v[1]) }

// GForKSwayU is the first-order uncertainty of GForKSway.
func GForKSwayU[T Float](k, gb Measured[T]) (Uncertain[T], error) {
	return runSeamU(gForKSwayFn, gForKSwayPlain[T], k, gb)
}

// GForKSwayPropagate is GForKSwayU with slices, a correlation matrix and the full gradient.
func GForKSwayPropagate[T Float](values, devs []T, corr [][]T) (Propagated[T], error) {
	return runSeam(gForKSwayFn, gForKSwayPlain[T], values, devs, corr, true)
}

// ---- stability_functions (Functions) ----

// FunctionsUncertain holds both stability functions of Functions.
type FunctionsUncertain[T Float] struct {
	First, Second Uncertain[T]
}

// FunctionsPropagated holds both stability functions with their gradients.
type FunctionsPropagated[T Float] struct {
	First, Second Propagated[T]
}

func stabilitySlopes(p float64) [2]float64 {
	if math.Pi*math.Pi*p <= 4.0 {
		return stabilitySlopesSeries(p)
	}
	return stabilitySlopesClosed(p)
}

func stabilitySlopesSeries(p float64) [2]float64 {
	pi := math.Pi
	z := pi * pi * p
	{
		var f, df, g, dg, ff, dff, sv, dsv float64
		pz, pq, lastPz, lastPqBefore := 1.0, 1.0, 1.0, 1.0
		factPrev, sign := 1.0, 1.0
		for n := 1; n <= 16; n++ {
			nf := float64(n)
			fact := factPrev * float64(2*n) * float64(2*n+1)
			a := sign * 2.0 * nf / fact
			b := sign / fact
			sK := sign / factPrev
			f += a * pz
			g += b * pz
			ff += a * pq
			sv += sK * pq
			if n > 1 {
				df += a * (nf - 1.0) * lastPz
				dg += b * (nf - 1.0) * lastPz
				dff += a * (nf - 1.0) * lastPqBefore * 0.25
				dsv += sK * (nf - 1.0) * lastPqBefore * 0.25
			}
			lastPz = pz
			lastPqBefore = pq
			pz *= z
			pq *= z * 0.25
			factPrev = fact
			sign = -sign
		}
		q := sv * ff
		dq := dsv*ff + sv*dff
		c1, c2 := 4.0*f/q, 4.0*g/q
		return [2]float64{pi * pi * (4.0*df - c1*dq) / q, pi * pi * (4.0*dg - c2*dq) / q}
	}
}

func stabilitySlopesClosed(p float64) [2]float64 {
	pi := math.Pi
	w := pi * math.Sqrt(p)
	h := 0.5 * w
	sh, ch := math.Sin(h), math.Cos(h)
	fw, fh := math.Sin(w)-w*math.Cos(w), sh-h*ch
	gw, halfSin := w-math.Sin(w), math.Sin(0.5*w)
	den := 4.0 * sh * fh
	denSlope := 2.0 * (ch*fh + h*sh*sh)
	n1 := w * fw
	n2 := w * gw
	dn1 := fw + w*w*math.Sin(w)
	dn2 := gw + w*2.0*halfSin*halfSin
	dwDp := pi * pi / (2.0 * w)
	return [2]float64{(dn1 - n1/den*denSlope) / den * dwDp, (dn2 - n2/den*denSlope) / den * dwDp}
}

func functionsRun[T Float](values, devs []T, corr [][]T, full bool) (FunctionsPropagated[T], error) {
	if len(values) != 1 || len(devs) != 1 {
		return FunctionsPropagated[T]{}, &InvalidInputError{Name: "values", Reason: fmt.Sprintf("need %d values and %d standard deviations", 1, 1)}
	}
	c, err := newCovariance(devs, corr, []string{"p"})
	if err != nil {
		return FunctionsPropagated[T]{}, err
	}
	plain, err := Functions(values[0])
	if err != nil {
		return FunctionsPropagated[T]{}, err
	}
	pv, sd := float64(values[0]), float64(devs[0])
	var warning *Warning
	if sd > 0 && (pv-2.0*sd < 0 || pv+2.0*sd >= 4.0) {
		warning = warningFor("p")
	}
	d := stabilitySlopes(pv)
	out := [2]Propagated[T]{}
	for i := range out {
		p, err := finish(c, plain[i], []float64{d[i]}, warning, full)
		if err != nil {
			p = Propagated[T]{Uncertain: unavailable[T]("input gradient or propagated std_dev is not finite")}
		}
		out[i] = p
	}
	if _, err := Available(out[0].Uncertain, out[1].Uncertain); err != nil {
		return FunctionsPropagated[T]{}, err
	}
	return FunctionsPropagated[T]{First: out[0], Second: out[1]}, nil
}

// FunctionsU is the first-order uncertainty of both outputs of Functions.
func FunctionsU[T Float](p Measured[T]) (FunctionsUncertain[T], error) {
	r, err := functionsRun([]T{p.Value}, []T{p.StdDev}, nil, false)
	if err != nil {
		return FunctionsUncertain[T]{}, err
	}
	return FunctionsUncertain[T]{First: r.First.Uncertain, Second: r.Second.Uncertain}, nil
}

// FunctionsPropagate is FunctionsU with slices, a correlation matrix and full gradients.
func FunctionsPropagate[T Float](values, devs []T, corr [][]T) (FunctionsPropagated[T], error) {
	return functionsRun(values, devs, corr, true)
}
