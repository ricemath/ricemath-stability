package stability

import (
	"errors"
	"fmt"
	"math"
)

// Measured is a nominal input and its nonnegative, finite standard deviation,
// in the units of the input.
type Measured[T Float] struct {
	Value, StdDev T
}

// NewMeasured builds an input; the nominal domain is checked by the receiver.
// It returns a *BadStdDevError for a negative, infinite or NaN StdDev.
func NewMeasured[T Float](value, stdDev T) (Measured[T], error) {
	if !isFinite(stdDev) || stdDev < 0 {
		return Measured[T]{}, &BadStdDevError{}
	}
	return Measured[T]{Value: value, StdDev: stdDev}, nil
}

// Exact builds an input with standard deviation 0.
func Exact[T Float](value T) Measured[T] { return Measured[T]{Value: value} }

// WarningKind classifies a warning.
type WarningKind string

// NearLimit marks an interval of two standard deviations that crosses a limit or seam.
const NearLimit WarningKind = "near_limit"

// Warning names the input or branch quantity that caused it.
type Warning struct {
	Kind  WarningKind
	Input string
}

// String formats the warning as "near_limit: input".
func (w Warning) String() string { return string(w.Kind) + ": " + w.Input }

// Uncertain is an output with its standard deviation. A non-nil Err marks an
// unavailable output: Value and StdDev are then NaN.
type Uncertain[T Float] struct {
	Value, StdDev T
	Warning       *Warning
	Err           error
}

// String formats "value +/- std_dev" and appends any warning or error.
func (u Uncertain[T]) String() string {
	s := fmt.Sprintf("%v +/- %v", u.Value, u.StdDev)
	if u.Err != nil {
		return s + " (" + u.Err.Error() + ")"
	}
	if u.Warning != nil {
		s += " (warning: " + u.Warning.String() + ")"
	}
	return s
}

// Propagated is one output with its full gradient in plain argument order,
// including derivatives with respect to exact inputs.
type Propagated[T Float] struct {
	Uncertain[T]
	Gradient []T
}

// Sentinels for errors.Is.
var (
	ErrBadStdDev      = errors.New("std_dev is negative, infinite or NaN")
	ErrBadCorrelation = errors.New("invalid correlation matrix")
	ErrUnavailable    = errors.New("unavailable")
)

// BadStdDevError reports an invalid standard deviation; Input is empty when
// the value was built alone.
type BadStdDevError struct{ Input string }

func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return fmt.Sprintf("std_dev of input `%s` is negative, infinite or NaN", e.Input)
}

// Is reports whether target is ErrBadStdDev.
func (e *BadStdDevError) Is(target error) bool { return target == ErrBadStdDev }

// BadCorrelationError reports a matrix that is not a correlation matrix.
type BadCorrelationError struct{ Reason string }

func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// Is reports whether target is ErrBadCorrelation.
func (e *BadCorrelationError) Is(target error) bool { return target == ErrBadCorrelation }

// UnavailableError says why an output has no meaningful uncertainty.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// Is reports whether target is ErrUnavailable.
func (e *UnavailableError) Is(target error) bool { return target == ErrUnavailable }

// unavailable builds an output with NaN value, NaN deviation and a reason.
func unavailable[T Float](reason string) Uncertain[T] {
	nan := T(math.NaN())
	return Uncertain[T]{Value: nan, StdDev: nan, Err: &UnavailableError{Reason: reason}}
}

// Available checks a multiple-output result: it returns an *UnavailableError
// when no output is available, and the outputs unchanged otherwise.
func Available[T Float](outputs ...Uncertain[T]) ([]Uncertain[T], error) {
	for _, o := range outputs {
		if o.Err == nil {
			return outputs, nil
		}
	}
	return nil, &UnavailableError{Reason: "no output has a valid uncertainty"}
}

// covariance holds the validated covariance as a correlation factor.
type covariance struct {
	factor [][]float64
	dev    []float64
}

func newCovariance[T Float](devs []T, corr [][]T, names []string) (*covariance, error) {
	n := len(devs)
	for i, u := range devs {
		if !isFinite(u) || u < 0 {
			name := ""
			if i < len(names) {
				name = names[i]
			}
			return nil, &BadStdDevError{Input: name}
		}
	}
	bad := func(r string) error { return &BadCorrelationError{Reason: r} }
	c := &covariance{factor: make([][]float64, n), dev: make([]float64, n)}
	for i := range c.factor {
		c.factor[i] = make([]float64, n)
		c.dev[i] = float64(devs[i])
	}
	if corr == nil {
		for i := range c.factor {
			c.factor[i][i] = 1
		}
		return c, nil
	}
	if len(corr) != n {
		return nil, bad("must be square and match the inputs")
	}
	for _, row := range corr {
		if len(row) != n {
			return nil, bad("must be square and match the inputs")
		}
	}
	if err := cholesky(c, corr); err != nil {
		return nil, err
	}
	return c, nil
}

// cholesky fills the factor of a square matrix; it also supports singular
// positive semidefinite matrices.
func cholesky[T Float](c *covariance, corr [][]T) error {
	bad := func(r string) error { return &BadCorrelationError{Reason: r} }
	for i, row := range corr {
		if row[i] != 1 {
			return bad("must have diagonal 1")
		}
		for j, v := range row {
			if !isFinite(v) || abs(v) > 1 || corr[j][i] != v {
				return bad("must be finite and symmetric")
			}
		}
		for j := 0; j <= i; j++ {
			r := float64(row[j])
			for k := 0; k < j; k++ {
				r -= c.factor[i][k] * c.factor[j][k]
			}
			pivot := c.factor[j][j]
			switch {
			case i == j:
				if r < 0 {
					return bad("must be positive semidefinite")
				}
				c.factor[i][j] = math.Sqrt(r)
			case pivot > 0:
				c.factor[i][j] = r / pivot
			case r != 0:
				return bad("must be positive semidefinite")
			}
		}
	}
	return c, nil
}

// deviation is the square root of g' C g; exact inputs add nothing.
func (c *covariance) deviation(g []float64) float64 {
	norm := 0.0
	for k := range c.dev {
		sum := 0.0
		for i := 0; i < len(c.dev) && i < len(g); i++ {
			if c.dev[i] > 0 {
				sum += g[i] * c.dev[i] * c.factor[i][k]
			}
		}
		norm = math.Hypot(norm, sum)
	}
	return norm
}

// finish rounds once to T and rejects a gradient or deviation that is not finite.
func finish[T Float](c *covariance, value T, gradient []float64, w *Warning, full bool) (Propagated[T], error) {
	g := append([]float64(nil), gradient...)
	if !full {
		for i, u := range c.dev {
			if u <= 0 && i < len(g) {
				g[i] = 0
			}
		}
	}
	sd := T(c.deviation(g))
	out := make([]T, len(g))
	finite := isFinite(sd)
	for i, v := range g {
		out[i] = T(v)
		finite = finite && isFinite(out[i])
	}
	if !finite {
		return Propagated[T]{}, &UnavailableError{Reason: "input gradient or propagated std_dev is not finite"}
	}
	return Propagated[T]{Uncertain: Uncertain[T]{Value: value, StdDev: sd, Warning: w}, Gradient: out}, nil
}

// Propagate computes first-order propagation for one output. gradient holds
// the partial derivatives in argument order; corr is nil for independent
// inputs. The gradient of exact inputs is kept but adds no variance. A non-nil
// w is attached as the warning.
func Propagate[T Float](value T, gradient []T, inputs []Measured[T], names []string, corr [][]T, w *Warning) (Propagated[T], error) {
	devs := make([]T, len(inputs))
	for i, m := range inputs {
		devs[i] = m.StdDev
	}
	c, err := newCovariance(devs, corr, names)
	if err != nil {
		return Propagated[T]{}, err
	}
	g := make([]float64, len(gradient))
	for i, v := range gradient {
		g[i] = float64(v)
	}
	return finish(c, value, g, w, true)
}

func warningFor(input string) *Warning { return &Warning{Kind: NearLimit, Input: input} }

// positiveWarning warns for the first input with a deviation whose value is
// within two deviations of zero.
func positiveWarning[T Float](inputs []Measured[T], names []string) *Warning {
	for i, m := range inputs {
		if i < len(names) && m.StdDev > 0 && float64(m.Value)-2*float64(m.StdDev) <= 0 {
			return warningFor(names[i])
		}
	}
	return nil
}

// rangeLimit is an allowed interval; Open excludes the upper limit.
type rangeLimit struct {
	Low, High float64
	Open      bool
}

// rangeWarning warns when an input with a deviation leaves its limits within two deviations.
// It only warns: the caller still returns the full result with a nil error.
func rangeWarning[T Float](inputs []Measured[T], names []string, limits []rangeLimit) *Warning {
	for i, m := range inputs {
		if i >= len(limits) || i >= len(names) {
			break
		}
		v, u, l := float64(m.Value), float64(m.StdDev), limits[i]
		upper := v + 2*u
		if u > 0 && (v-2*u < l.Low || upper > l.High || (l.Open && upper >= l.High)) {
			return warningFor(names[i])
		}
	}
	return nil
}

// nearSeam is true when the seam quantity g lies within two of its own deviations of zero.
func (c *covariance) nearSeam(g float64, gGradient []float64) bool {
	s := c.deviation(gGradient)
	return s > 0 && math.Abs(g) <= 2*s
}

// seamResult compares all side gradients (every applicable side combination),
// keeps the complete gradient with the largest deviation u, scales it so that
// std_dev = u + s, and reports near_limit. A step s above 0.01 u is a jump:
// the output is unavailable. window is the movement within two deviations
// when the sides touch without a slope change; it never lowers s.
func seamResult[T Float](c *covariance, value T, sides [][]float64, step, window float64, seam string, full bool) Propagated[T] {
	if step <= 1e-12*math.Abs(float64(value)) {
		step = 0
	}
	var chosen []float64
	u := -1.0
	for _, side := range sides {
		if d := c.deviation(side); d > u {
			chosen, u = side, d
		}
	}
	if chosen == nil || math.IsNaN(step) || math.IsInf(step, 0) || step > 0.01*u {
		return Propagated[T]{Uncertain: unavailable[T]("jump across a formula seam within two standard deviations")}
	}
	step = math.Max(step, window)
	factor := 1.0
	if u > 0 {
		factor = (u + step) / u
	}
	g := make([]float64, len(chosen))
	for i, v := range chosen {
		g[i] = v * factor
	}
	p, err := finish(c, value, g, warningFor(seam), full)
	if err != nil {
		return Propagated[T]{Uncertain: unavailable[T]("input gradient or propagated std_dev is not finite")}
	}
	return p
}
