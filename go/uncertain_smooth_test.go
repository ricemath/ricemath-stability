package stability

import (
	"errors"
	"math"
	"strings"
	"testing"

	"ricemath.com/stability/internal/fixture"
)

// replayEntry connects a reference-table function name to its Go forms. The
// table is shared by all functions; a function that is not listed here is
// counted as pending, so the remaining group only adds entries.
type replayEntry struct {
	fn   *smoothFn
	prop func(values, devs []float64, corr [][]float64) (Propagated[float64], error)
}

var replayRegistry = map[string]replayEntry{
	"euler_load":            {eulerLoadFn, EulerLoadPropagate[float64]},
	"euler_stress":          {eulerStressFn, EulerStressPropagate[float64]},
	"euler_slenderness":     {eulerSlendernessFn, EulerSlendernessPropagate[float64]},
	"rankine_stress":        {rankineStressFn, RankineStressPropagate[float64]},
	"ltb_moment":            {ltbMomentFn, LtbMomentPropagate[float64]},
	"ltb_length":            {ltbLengthFn, LtbLengthPropagate[float64]},
	"plate_critical_stress": {plateCriticalStressFn, PlateCriticalStressPropagate[float64]},
	"torsional_load":        {torsionalLoadFn, TorsionalLoadPropagate[float64]},
}

// smoothGroup lists the functions of this group.
var smoothGroup = []string{
	"euler_load", "euler_stress", "euler_slenderness", "rankine_stress",
	"ltb_moment", "ltb_length", "plate_critical_stress", "torsional_load",
}

func uncertainTable(t testing.TB) *fixture.Table {
	t.Helper()
	table, err := fixture.Read(repoPath(t, "tests/data/uncertain_reference.tsv"))
	require(t, err == nil, err)
	return table
}

func linkedMatrix(n int) [][]float64 {
	m := make([][]float64, n)
	for i := range m {
		m[i] = make([]float64, n)
		for j := range m[i] {
			m[i][j] = 1
		}
	}
	return m
}

func replayRow(t *testing.T, entry replayEntry, values, devs, wantGrad []float64, wantSD float64, cc, name, vals string) {
	t.Helper()
	var corr [][]float64
	switch cc {
	case "identity":
	case "linked":
		corr = linkedMatrix(len(values))
	default:
		t.Fatalf("unknown correlation %q", cc)
	}
	p, err := entry.prop(values, devs, corr)
	require(t, err == nil, name, vals, err)
	plain, err := entry.fn.plain(values)
	require(t, err == nil, err)
	require(t, math.Float64bits(p.Value) == math.Float64bits(plain), "nominal bits", name, p.Value, plain)
	require(t, len(p.Gradient) == len(wantGrad), "gradient length", name)
	scale := 0.0
	for i, g := range wantGrad {
		require(t, math.Abs(p.Gradient[i]-g) <= 1e-9*math.Abs(g), "gradient", name, i, p.Gradient[i], g)
		scale += math.Abs(g * devs[i])
	}
	require(t, math.Abs(p.StdDev-wantSD) <= 1e-9*math.Max(wantSD, scale), "std_dev", name, cc, p.StdDev, wantSD)
	require(t, p.Err == nil && p.Warning == nil, "no warning at a smooth point", name, p.Warning)
}

// Given every reference-table case for this group, when the Go replay runs, then
// nominal bits, gradients and standard deviations agree with the table.
func TestUncertainSmoothReplay(t *testing.T) {
	table := uncertainTable(t)
	col := func(name string) int {
		i := table.Col(name)
		require(t, i >= 0, "missing column", name)
		return i
	}
	cf, cv, cs, cc, cg, co := col("function"), col("values"), col("std_dev"), col("correlation"), col("gradient"), col("output_std_dev")
	seen := map[string]int{}
	pending := 0
	for _, row := range table.Rows {
		entry, ok := replayRegistry[row[cf]]
		if !ok {
			pending++
			continue
		}
		seen[row[cf]]++
		values, err := fixture.Floats(row[cv], ",")
		require(t, err == nil, err)
		devs, err := fixture.Floats(row[cs], ",")
		require(t, err == nil, err)
		wantGrad, err := fixture.Floats(row[cg], ",")
		require(t, err == nil, err)
		replayRow(t, entry, values, devs, wantGrad, number(t, row[co]), row[cc], row[cf], row[cv])
	}
	for _, name := range smoothGroup {
		require(t, seen[name] > 0, "no reference case replayed for", name)
	}
	total := 0
	for _, n := range seen {
		total += n
	}
	t.Logf("replayed %d smooth cases; %d cases of other functions pending", total, pending)
}

// Given the canonical table, when the fixture is read, then the original file is used directly.
func TestUncertainSmoothFixtureIntegrity(t *testing.T) {
	table := uncertainTable(t)
	require(t, len(table.Rows) > 0 && table.Col("output_std_dev") >= 0, "table shape")
	_, err := fixture.Read("testdata/uncertain_reference.tsv")
	require(t, err != nil, "no standalone copy is expected: the original table is read directly")
}

func TestUncertainSmoothPropagationForms(t *testing.T) {
	// Given independent, exact and linked inputs, when U and Propagate run, then they agree and obey the covariance formula.
	in := []Measured[float64]{{200000, 20}, {8, 0.0008}, Exact(4.0)}
	u, err := EulerLoadU(in[0], in[1], in[2])
	require(t, err == nil, err)
	p, err := EulerLoadPropagate([]float64{200000, 8, 4}, []float64{20, 0.0008, 0}, nil)
	require(t, err == nil, err)
	require(t, u.Value == p.Value && u.StdDev == p.StdDev, "U equals Propagate", u, p)
	g := p.Gradient
	want := math.Hypot(g[0]*20, g[1]*0.0008)
	require(t, closeTo(p.StdDev, want), "exact input adds no variance", p.StdDev, want)
	require(t, g[2] != 0, "gradient of an exact input is kept")
	exact, err := EulerLoadU(Exact(200000.0), Exact(8.0), Exact(4.0))
	require(t, err == nil && exact.StdDev == 0, exact, err)
	// Given a full correlation matrix, the variance is the full double sum.
	rho := [][]float64{{1, 0.5, 0.3}, {0.5, 1, 0.1}, {0.3, 0.1, 1}}
	devs := []float64{20, 0.0008, 0.0004}
	q, err := EulerLoadPropagate([]float64{200000, 8, 4}, devs, rho)
	require(t, err == nil, err)
	v := 0.0
	for i := range rho {
		for j := range rho {
			v += q.Gradient[i] * devs[i] * rho[i][j] * q.Gradient[j] * devs[j]
		}
	}
	require(t, closeTo(q.StdDev, math.Sqrt(v)), "full covariance", q.StdDev, math.Sqrt(v))
	// Units: a stress result scales with its input units.
	s1, err1 := EulerStressU(Measured[float64]{200000, 20}, Measured[float64]{100, 1})
	s2, err2 := EulerStressU(Measured[float64]{200, 0.02}, Measured[float64]{100, 1})
	require(t, err1 == nil && err2 == nil, "stress units errors", err1, err2)
	require(t, closeTo(s1.StdDev, s2.StdDev*1000), "stress units", s1.StdDev, s2.StdDev)
}

func TestUncertainSmoothDiagnostics(t *testing.T) {
	// Given invalid inputs, when the calls run, then typed errors name the offending input.
	_, err := EulerLoadU(Measured[float64]{1, 0.1}, Measured[float64]{1, -1}, Exact(1.0))
	var bad *BadStdDevError
	require(t, errors.As(err, &bad) && bad.Input == "i", err)
	_, err = EulerLoadU(Exact(-1.0), Exact(1.0), Exact(1.0))
	var inv *InvalidInputError
	require(t, errors.As(err, &inv) && inv.Name == "e", err)
	_, err = TorsionalLoadPropagate([]float64{1, 2}, []float64{0, 0}, nil)
	require(t, errors.As(err, &inv), err)
	_, err = EulerStressPropagate([]float64{1, 1}, []float64{0.1, 0.1}, [][]float64{{1, 2}, {2, 1}})
	require(t, errors.Is(err, ErrBadCorrelation), err)
	// Given an interval near a limit, the call returns a complete result, a nil error and a warning.
	r, err := EulerSlendernessU(Measured[float64]{200000, 1}, Measured[float64]{10, 6})
	require(t, err == nil && r.Warning != nil && r.Warning.Kind == NearLimit && r.Warning.Input == "stress", r, err)
	require(t, !math.IsNaN(r.Value) && r.StdDev > 0 && strings.Contains(r.String(), "near_limit: stress"), r)
	c, err := LtbLengthU(Exact(2e5), Exact(8e4), Exact(1e6), Exact(1e4), Measured[float64]{1e9, 1e9}, Exact(1e8))
	require(t, err == nil && c.Warning != nil && c.Warning.Input == "cw", c, err)
	n, err := PlateCriticalStressU(Exact(4.0), Exact(2e5), Measured[float64]{0.3, 0.1}, Exact(10.0), Exact(100.0))
	require(t, err == nil && n.Warning == nil, n, err)
	n, err = PlateCriticalStressU(Exact(4.0), Exact(2e5), Measured[float64]{0.45, 0.04}, Exact(10.0), Exact(100.0))
	require(t, err == nil && n.Warning != nil && n.Warning.Input == "nu", n, err)
}

// Given float32 inputs, when the forms run, then the nominal value has the plain float32 bits.
func TestUncertainSmoothFloat32(t *testing.T) {
	u, err := RankineStressU(Measured[float32]{250, 5}, Measured[float32]{200000, 1000}, Measured[float32]{80, 1})
	require(t, err == nil, err)
	plain, err := RankineStress(float32(250), 200000, 80)
	require(t, err == nil && math.Float32bits(u.Value) == math.Float32bits(plain) && u.StdDev > 0, u, err)
	for _, f := range []func() (Uncertain[float32], error){
		func() (Uncertain[float32], error) { return EulerStressU(Exact[float32](200), Exact[float32](100)) },
		func() (Uncertain[float32], error) { return EulerSlendernessU(Exact[float32](200), Exact[float32](100)) },
		func() (Uncertain[float32], error) {
			return TorsionalLoadU(Exact[float32](2e5), Exact[float32](8e4), Exact[float32](1e4), Exact[float32](1e10), Exact[float32](3000), Exact[float32](50))
		},
	} {
		_, err := f()
		require(t, err == nil, err)
	}
}
