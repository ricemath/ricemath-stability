package stability

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func closeTo(a, b float64) bool { return math.Abs(a-b) <= 1e-12*(1+math.Abs(b)) }

// Given measured inputs and a gradient, when propagation runs with omitted, identity or
// nonidentity correlation, then the variance is the full double sum and exact inputs add zero.
func TestUncertainCorrelatedAndExactInputs(t *testing.T) {
	in := []Measured[float64]{{1, 0.1}, {2, 0.2}, Exact(3.0)}
	g := []float64{2, -1, 5}
	names := []string{"a", "b", "c"}
	id := [][]float64{{1, 0, 0}, {0, 1, 0}, {0, 0, 1}}
	rho := [][]float64{{1, 0.5, 0.3}, {0.5, 1, 0.1}, {0.3, 0.1, 1}}
	want := math.Sqrt(0.2*0.2 + 0.2*0.2)
	for _, corr := range [][][]float64{nil, id} {
		p, err := Propagate(1.0, g, in, names, corr, nil)
		if err != nil || !closeTo(p.StdDev, want) || p.Gradient[2] != 5 {
			t.Fatalf("got %v %v", p, err)
		}
	}
	p, err := Propagate(1.0, g, in, names, rho, nil)
	v := 0.0
	for i := 0; i < 3; i++ {
		for j := 0; j < 3; j++ {
			v += g[i] * in[i].StdDev * rho[i][j] * g[j] * in[j].StdDev
		}
	}
	if err != nil || !closeTo(p.StdDev, math.Sqrt(v)) {
		t.Fatalf("got %v want %v (%v)", p.StdDev, math.Sqrt(v), err)
	}
	exact := []Measured[float64]{Exact(1.0), Exact(2.0), Exact(3.0)}
	p, err = Propagate(1.0, g, exact, names, rho, nil)
	if err != nil || p.StdDev != 0 {
		t.Fatalf("exact: %v %v", p, err)
	}
	badCorr := [][]float64{{1, 2, 0}, {2, 1, 0}, {0, 0, 1}}
	if _, err = Propagate(1.0, g, in, names, badCorr, nil); !errors.Is(err, ErrBadCorrelation) {
		t.Fatalf("got %v", err)
	}
}

// Given negative, infinite or NaN deviations, when validation runs, then errors.As finds a typed error naming std_dev.
func TestUncertainInvalidStdDevs(t *testing.T) {
	for _, s := range []float64{-1, math.Inf(1), math.NaN()} {
		_, err := NewMeasured(1.0, s)
		var e *BadStdDevError
		if !errors.As(err, &e) || !strings.Contains(err.Error(), "std_dev") || !errors.Is(err, ErrBadStdDev) {
			t.Fatalf("%v: %v", s, err)
		}
		in := []Measured[float64]{{1, s}}
		_, err = Propagate(1.0, []float64{1}, in, []string{"x"}, nil, nil)
		if !errors.As(err, &e) || e.Input != "x" || !strings.Contains(err.Error(), "std_dev of input `x`") {
			t.Fatalf("%v: %v", s, err)
		}
	}
}

// Given inputs inside and outside ranges, when intervals are evaluated, then a crossing warns and still gives a result.
func TestUncertainRangeBoundaries(t *testing.T) {
	names := []string{"x"}
	lim := []rangeLimit{{0, 10, false}}
	if w := rangeWarning([]Measured[float64]{{5, 1}}, names, lim); w != nil {
		t.Fatal(w)
	}
	in := []Measured[float64]{{9, 1}}
	w := rangeWarning(in, names, lim)
	if w == nil || w.Kind != NearLimit {
		t.Fatal(w)
	}
	p, err := Propagate(1.0, []float64{1}, in, names, nil, w)
	if err != nil || p.Warning == nil || !strings.Contains(p.String(), "warning: near_limit: x") {
		t.Fatalf("%v %v", p, err)
	}
	if rangeWarning([]Measured[float64]{{10, 0}}, names, lim) != nil {
		t.Fatal("exact input must not warn")
	}
	if rangeWarning([]Measured[float64]{{8, 1}}, names, []rangeLimit{{0, 10, true}}) == nil {
		t.Fatal("open upper limit reached")
	}
	if positiveWarning([]Measured[float64]{{1.5, 1}}, names) == nil || positiveWarning([]Measured[float64]{{5, 1}}, names) != nil {
		t.Fatal("positive warning")
	}
}

// Given seams near their quantities, when the step is small, then the largest gradient is kept and std_dev is u + s.
func TestUncertainSeams(t *testing.T) {
	c, err := newCovariance([]float64{0.1, 0.2}, [][]float64{{1, 0.5}, {0.5, 1}}, []string{"a", "b"})
	if err != nil {
		t.Fatal(err)
	}
	sides := [][]float64{{1, 0}, {0, 3}, {-3, 1}, {1, 1}}
	best := 0.0
	for _, s := range sides {
		best = math.Max(best, c.deviation(s))
	}
	if !c.nearSeam(0.01, []float64{1, 0}) || c.nearSeam(1, []float64{1, 0}) {
		t.Fatal("nearSeam")
	}
	r := seamResult(c, 10.0, sides, 0.001*best, 0, "seam", true)
	if r.Err != nil || !closeTo(r.StdDev, best+0.001*best) || r.Warning == nil || r.Warning.Input != "seam" {
		t.Fatalf("%v", r)
	}
	if got := c.deviation(r.Gradient); !closeTo(got, r.StdDev) {
		t.Fatalf("gradient scale %v vs %v", got, r.StdDev)
	}
	zero, covErr := newCovariance([]float64{0, 0}, nil, []string{"a", "b"})
	if covErr != nil {
		t.Fatalf("%v", covErr)
	}
	z := seamResult(zero, 10.0, sides, 0, 0, "seam", true)
	if z.Err != nil || z.StdDev != 0 || z.Warning == nil {
		t.Fatalf("%v", z)
	}
}

// Given a seam step above 0.01 u, when outputs are evaluated, then the output is NaN with an Err and others stay.
func TestUncertainJumpAvailability(t *testing.T) {
	c, covErr := newCovariance([]float64{0.1}, nil, []string{"a"})
	if covErr != nil {
		t.Fatalf("%v", covErr)
	}
	bad := seamResult(c, 10.0, [][]float64{{1}, {2}}, 0.5, 0, "seam", true)
	var ue *UnavailableError
	if !errors.As(bad.Err, &ue) || !math.IsNaN(bad.Value) || !math.IsNaN(bad.StdDev) {
		t.Fatalf("%v", bad)
	}
	ok := Uncertain[float64]{Value: 1, StdDev: 0.1}
	if out, err := Available(bad.Uncertain, ok); err != nil || len(out) != 2 || out[1] != ok {
		t.Fatalf("%v %v", out, err)
	}
	if _, err := Available(bad.Uncertain); !errors.Is(err, ErrUnavailable) {
		t.Fatal(err)
	}
	if !strings.Contains(bad.String(), "unavailable") {
		t.Fatal(bad.String())
	}
	in := []Measured[float64]{{1, 1}}
	if _, err := Propagate(1.0, []float64{math.Inf(1)}, in, []string{"a"}, nil, nil); !errors.Is(err, ErrUnavailable) {
		t.Fatal(err)
	}
}

// Given float32 inputs, when propagation runs, then the generic code rounds once to float32.
func TestUncertainFloat32(t *testing.T) {
	p, err := Propagate(float32(1), []float32{3}, []Measured[float32]{{1, 0.5}}, []string{"a"}, nil, nil)
	if err != nil || p.StdDev != 1.5 {
		t.Fatalf("%v %v", p, err)
	}
}
