package stability

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"
)

func must[T Float](t *testing.T, v T, err error) T {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func near[T Float](t *testing.T, got, want, bound T) {
	t.Helper()
	if !(abs(got-want) <= bound) {
		t.Fatalf("got %v want %v bound %v", got, want, bound)
	}
}

func inputError(t *testing.T, err error, name string) {
	t.Helper()
	var e *InvalidInputError
	if !errors.As(err, &e) || e.Name != name {
		t.Fatalf("got %v want invalid %s", err, name)
	}
}

func TestEulerReplay(t *testing.T) {
	eulerReplay[float64](t, []int{4, 3, 3})
	eulerReplay[float32](t, []int{5, 4, 3})
}

func eulerReplay[T Float](t *testing.T, counts []int) {
	a := replay3(t, "euler_load", EulerLoad[T])
	b := replay2(t, "euler_stress", EulerStress[T])
	c := replay2(t, "euler_slenderness", EulerSlenderness[T])
	for j, r := range []replayReport{a, b, c} {
		if r.Rows != []int{12, 25, 9}[j] || r.ErrorRows != counts[j] {
			t.Fatal(r)
		}
	}
	f := replay4(t, "foundation", "euler_load_foundation", EulerLoadFoundation[T])
	s := replay7(t, "stepped_column", "stepped_column_factor", SteppedColumnFactor[T])
	if f.Rows != 17 || s.Rows != 26 || s.ErrorRows != 8 {
		t.Fatal(f, s)
	}
}

func TestEulerSlendernessInvertsStress(t *testing.T) {
	for _, s := range []float64{1, 100, 250, 1e4} {
		l, err := EulerSlenderness(2e5, s)
		v, e := EulerStress(2e5, must(t, l, err))
		near(t, must(t, v, e), s, 4*epsilon[float64]()*s)
	}
}

func TestEulerLoadLengthAndArea(t *testing.T) {
	p, e := EulerLoad(2e5, 1e6, 3000.0)
	q, f := EulerLoad(2e5, 1e6, 6000.0)
	near(t, must(t, p, e), 4*must(t, q, f), 4*epsilon[float64]()*p)
	a, b := EulerStress(float32(2e5), 50)
	c, d := EulerStress(float32(2e5), 100)
	near(t, must(t, a, b), 4*must(t, c, d), 4*epsilon[float32]()*a)
	p, e = EulerLoad(200000.0, 1e6, 3000)
	s, f := EulerStress(200000.0, 3000/math.Sqrt(1e6/1000.0))
	near(t, must(t, p, e), must(t, s, f)*1000, 8*epsilon[float64]()*p)
}

func TestEulerLoadFoundationProperties(t *testing.T) {
	z, err := EulerLoadFoundation(200e9, 8e-6, 4.0, 0)
	p, e := EulerLoad(200e9, 8e-6, 4.0)
	if err != nil || z != [2]float64{must(t, p, e), 1} {
		t.Fatal(z, err)
	}
	low, e := EulerLoadFoundation(200e9, 8e-6, 4.0, 1e5)
	high, f := EulerLoadFoundation(200e9, 8e-6, 4.0, 1e6)
	if e != nil || f != nil || high[0] < low[0] {
		t.Fatal(low, high, e, f)
	}
	long, e := EulerLoadFoundation(200e9, 8e-6, 1e8, 1e6)
	limit := 2 * math.Sqrt(1e6*200e9*8e-6)
	if e != nil || long[0] < limit*(1-1e-12) || math.Abs(long[0]-limit)/limit >= 1e-7 {
		t.Fatal(long, e)
	}
	for j, name := range []string{"e", "i", "l", "k_f"} {
		v := []float64{1, 1, 1, 0}
		v[j] = -1
		_, e := EulerLoadFoundation(v[0], v[1], v[2], v[3])
		inputError(t, e, name)
	}
	_, e = EulerLoadFoundation(math.MaxFloat64, math.MaxFloat64, 1.0, 0)
	if !errors.Is(e, ErrNotFinite) {
		t.Fatal(e)
	}
}

func TestSteppedColumnFactorProperties(t *testing.T) {
	steppedProperties[float64](t)
	steppedProperties[float32](t)
}

func steppedProperties[T Float](t *testing.T) {
	for _, split := range []float64{0.25, 1, 4} {
		p, e := SteppedColumnFactor(T(200), T(3), T(split), T(1), T(3), T(1), T(1))
		q, f := EulerLoad(T(200), T(3), T(2*(split+1)))
		near(t, must(t, p, e), must(t, q, f), 16*epsilon[T]()*q)
	}
	base, e := SteppedColumnFactor(T(200), T(1), T(1), T(1), T(1), T(1), T(0.2))
	a, f := SteppedColumnFactor(T(200), T(2), T(1), T(1), T(1), T(1), T(0.2))
	b, g := SteppedColumnFactor(T(200), T(1), T(1), T(1), T(2), T(1), T(0.2))
	if must(t, a, f) <= must(t, base, e) || must(t, b, g) <= base {
		t.Fatal(base, a, b)
	}
	for j, name := range []string{"e", "i1", "l1", "n1", "i2", "l2", "n2"} {
		for _, bad := range []T{0, -1, T(math.NaN()), T(math.Inf(1))} {
			v := []T{1, 1, 1, 1, 1, 1, 1}
			v[j] = bad
			_, e := SteppedColumnFactor(v[0], v[1], v[2], v[3], v[4], v[5], v[6])
			inputError(t, e, name)
		}
	}
}

func TestEulerLoadInputs(t *testing.T) {
	_, e := EulerLoad(0.0, 0.0, 0.0)
	inputError(t, e, "e")
	_, e = EulerLoad(1.0, math.NaN(), 0.0)
	inputError(t, e, "i")
	_, e = EulerLoad(1.0, 1.0, -1.0)
	inputError(t, e, "l_eff")
	_, e = EulerStress(1.0, 0.0)
	inputError(t, e, "slenderness")
	_, e = EulerSlenderness(1.0, -1.0)
	inputError(t, e, "stress")
	_, e = EulerLoad(float32(math.MaxFloat32), float32(math.MaxFloat32), 1)
	if !errors.Is(e, ErrNotFinite) {
		t.Fatal(e)
	}
}

type replayCapture struct {
	*testing.T
	message string
}

func (c *replayCapture) Errorf(format string, args ...any) { c.message = fmt.Sprintf(format, args...) }

func TestReplayRejectsWrongResult(t *testing.T) {
	c := &replayCapture{T: t}
	replay3(c, "euler_load", func(e, i, l float64) (float64, error) { p, err := EulerLoad(e, i, l); return p * (1 + 1e-6), err })
	if !strings.HasPrefix(c.message, "failed rows") {
		t.Fatal(c.message)
	}
}
