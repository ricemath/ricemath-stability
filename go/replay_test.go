package stability

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-stability-rust/go/internal/fixture"
)

type (
	replayTester = testing.TB

	replayReport struct {
		Rows, ErrorRows, XRows int
		Worst                  float64
	}
)

func number(t replayTester, s string) float64 {
	t.Helper()
	v, ok, err := fixture.Float(s)
	require(t, err == nil, "bad number", s, err)
	if !ok {
		return math.NaN()
	}
	return v
}

func errorMatches(want string, err error) bool {
	var input *InvalidInputError
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		return errors.As(err, &input) && input.Name == name
	}
	return want == "NotFinite" && errors.Is(err, ErrNotFinite) || want == "NotConverged" && errors.Is(err, ErrNotConverged)
}

func readReplay[T Float](t replayTester, group string) *fixture.Table {
	t.Helper()
	suffix := ".tsv"
	if is32[T]() {
		suffix = "_f32.tsv"
	}
	folder := "../tests/data/"
	if group == "cases" {
		folder = "../tests/fixtures/"
	}
	table, err := fixture.Read(folder + group + suffix)
	require(t, err == nil, err)
	require(t, strings.Join(table.Columns, " ") == "function method case args index error o scale k x", "invalid columns", table.Columns)
	seen := make(map[string]bool)
	for _, c := range table.Rows {
		seen[c[0]+" "+c[1]] = true
		o, scale, k, x := number(t, c[6]), number(t, c[7]), number(t, c[8]), number(t, c[9])
		if c[5] == "-" {
			require(t, k >= 16 && scale > 0 && isFinite(o), "invalid bound", c)
		} else {
			require(t, isNaN(o) && isNaN(k) && c[9] == "-", "invalid error row", c)
		}
		_ = x // Parse route X even for functions not selected by this replay.
		args, err := fixture.Floats(c[3], ",")
		require(t, err == nil && len(args) > 0, "invalid arguments", c)
		_, err = strconv.ParseUint(c[4], 10, 32)
		require(t, err == nil, "invalid index", c)
	}
	if group == "cases" {
		for _, name := range strings.Fields("euler_load euler_stress euler_slenderness secant_max_stress secant_yield_stress johnson_transition johnson_stress rankine_stress k_braced k_sway torsional_load flexural_torsional_symmetric flexural_torsional_load ltb_moment ltb_length plate_k_compression plate_k_biaxial plate_critical_stress amplification_uniform_load amplification_point_load amplification_end_moments") {
			require(t, seen[name+" -"], "no rows of", name)
		}
	}
	return table
}

// replay checks |y-o| <= k*eps*scale and |y-x| <= k*eps*scale+|x-o|.
// It checks every file row, selects function/method, compares errors by kind/name,
// collects all failed checks, and returns counts and worst |y-o|/(float64(epsilon[T]())*scale).
func replay[T Float](t replayTester, group, function, method string, f func([]T) ([]T, error)) replayReport {
	t.Helper()
	table := readReplay[T](t, group)
	r := replayReport{}
	failures := []string{}
	for _, c := range table.Rows {
		if c[0] != function || c[1] != method {
			continue
		}
		r.Rows++
		raw, err := fixture.Floats(c[3], ",")
		require(t, err == nil, err)
		args := make([]T, len(raw))
		for j, v := range raw {
			args[j] = T(v)
		}
		values, err := f(args)
		at := fmt.Sprintf("%s %s %s %s index=%s", group, function, method, c[2], c[4])
		if c[5] != "-" {
			r.ErrorRows++
			if !errorMatches(c[5], err) {
				failures = append(failures, fmt.Sprintf("%s: want %s got %v", at, c[5], err))
			}
			continue
		}
		index, e := strconv.Atoi(c[4])
		require(t, e == nil, e)
		if err != nil || index >= len(values) {
			failures = append(failures, fmt.Sprintf("%s: missing value or error %v", at, err))
			continue
		}
		checkValues(t, group, c, values[index], at, &r, &failures)
	}
	if r.Rows == 0 {
		failures = append(failures, "no rows of "+function+" "+method)
	}
	if len(failures) > 0 {
		t.Errorf("failed rows: %d\n%s", len(failures), strings.Join(failures, "\n"))
	}
	t.Logf("%s %s %s: %+v", group, function, method, r)
	return r
}

func replay2[T Float](t replayTester, name string, f func(T, T) (T, error)) replayReport {
	return replay(t, "cases", name, "-", func(a []T) ([]T, error) { v, e := f(a[0], a[1]); return []T{v}, e })
}

func replay3[T Float](t replayTester, name string, f func(T, T, T) (T, error)) replayReport {
	return replay(t, "cases", name, "-", func(a []T) ([]T, error) { v, e := f(a[0], a[1], a[2]); return []T{v}, e })
}

func replay4[T Float](t replayTester, group, name string, f func(T, T, T, T) ([2]T, error)) replayReport {
	return replay(t, group, name, "-", func(a []T) ([]T, error) { v, e := f(a[0], a[1], a[2], a[3]); return v[:], e })
}

func replay7[T Float](t replayTester, group, name string, f func(T, T, T, T, T, T, T) (T, error)) replayReport {
	return replay(t, group, name, "-", func(a []T) ([]T, error) { v, e := f(a[0], a[1], a[2], a[3], a[4], a[5], a[6]); return []T{v}, e })
}

func checkValues[T Float](t replayTester, group string, c []string, v T, at string, r *replayReport, failures *[]string) {
	y, o, scale, k := float64(v), number(t, c[6]), number(t, c[7]), number(t, c[8])
	bound := k * float64(epsilon[T]()) * scale
	r.Worst = fmax(math.Abs(y-o)/(float64(epsilon[T]())*scale), r.Worst)
	if math.Abs(y-o) > bound || math.IsNaN(y) {
		*failures = append(*failures, fmt.Sprintf("%s: route O got %g oracle %g bound %g", at, y, o, bound))
	}
	if c[9] != "-" {
		r.XRows++
		x := number(t, c[9])
		if math.Abs(y-x) > bound+math.Abs(x-o) {
			*failures = append(*failures, at+": route X")
		}
		if group == "stepped_column" && math.Abs(x-o) > 1e-12*math.Abs(o) {
			*failures = append(*failures, at+": independent route X")
		}
	}
}
