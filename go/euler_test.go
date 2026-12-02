package stability

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"
)

func value[T Float](v T, err error) T {
	if err != nil {
		panic(err)
	}
	return v
}

func require(t replayTester, ok bool, detail ...any) {
	t.Helper()
	if !ok {
		t.Fatalf("%v", detail)
	}
}

func near[T Float](t *testing.T, got, want, bound T) {
	t.Helper()
	if abs(got-want) > bound || isNaN(got) {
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
		require(t, r.Rows == []int{12, 25, 9}[j] && r.ErrorRows == counts[j], r)
	}
	f := replay4(t, "foundation", "euler_load_foundation", EulerLoadFoundation[T])
	s := replay7(t, "stepped_column", "stepped_column_factor", SteppedColumnFactor[T])
	require(t, f.Rows == 17 && f.ErrorRows == 5 && s.Rows == 26 && s.ErrorRows == 8, f, s)
}

func TestEulerSlendernessInvertsStress(t *testing.T) {
	for _, s := range []float64{1, 100, 250, 1e4} {
		near(t, value(EulerStress(2e5, value(EulerSlenderness(2e5, s)))), s, 4*epsilon[float64]()*s)
	}
}

func TestEulerLoadLengthAndArea(t *testing.T) {
	p := value(EulerLoad(2e5, 1e6, 3000.0))
	near(t, p, 4*value(EulerLoad(2e5, 1e6, 6000.0)), 4*epsilon[float64]()*p)
	s := value(EulerStress(float32(2e5), 50))
	near(t, s, 4*value(EulerStress(float32(2e5), 100)), 4*epsilon[float32]()*s)
	near(t, value(EulerLoad(3.0, 1.0, 10.0)), 4*value(EulerStress(3.0, 20.0)), 1e-15)
}

func foundation[T Float](e, i, l, k T) [2]T {
	v, err := EulerLoadFoundation(e, i, l, k)
	if err != nil {
		panic(err)
	}
	return v
}

func TestEulerLoadFoundationProperties(t *testing.T) {
	require(t, foundation(200e9, 8e-6, 4.0, 0) == [2]float64{value(EulerLoad(200e9, 8e-6, 4.0)), 1}, "zero foundation")
	require(t, foundation(200e9, 8e-6, 4.0, 1e6)[0] >= foundation(200e9, 8e-6, 4.0, 1e5)[0], "monotonic foundation")
	long, limit := foundation(200e9, 8e-6, 1e8, 1e6)[0], 2*math.Sqrt(1e6*200e9*8e-6)
	require(t, long >= limit*(1-1e-12) && math.Abs(long-limit)/limit < 1e-7, long, limit)
	for j, name := range []string{"e", "i", "l", "k_f"} {
		v := []float64{1, 1, 1, 0}
		v[j] = -1
		_, e := EulerLoadFoundation(v[0], v[1], v[2], v[3])
		inputError(t, e, name)
	}
	_, e := EulerLoadFoundation(float32(1e30), float32(1e30), 1, 0)
	require(t, errors.Is(e, ErrNotFinite), e)
}

func TestSteppedColumnFactorProperties(t *testing.T) {
	steppedProperties[float64](t)
	steppedProperties[float32](t)
}

func steppedProperties[T Float](t *testing.T) {
	for _, split := range []float64{0.25, 1, 4} {
		p := value(SteppedColumnFactor(T(200), T(3), T(split), T(1), T(3), T(1), T(1)))
		q := value(EulerLoad(T(200), T(3), T(2*(split+1))))
		near(t, p, q, 16*epsilon[T]()*q)
	}
	base := value(SteppedColumnFactor(T(200), T(1), T(1), T(1), T(1), T(1), T(0.2)))
	require(t, value(SteppedColumnFactor(T(200), T(2), T(1), T(1), T(1), T(1), T(0.2))) > base && value(SteppedColumnFactor(T(200), T(1), T(1), T(1), T(2), T(1), T(0.2))) > base, "stiffness monotonicity")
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
	_, e = EulerStress(1.0, math.Inf(1))
	inputError(t, e, "slenderness")
	_, e = EulerSlenderness(1.0, 0.0)
	inputError(t, e, "stress")
	_, e = EulerLoad(float32(math.MaxFloat32), float32(math.MaxFloat32), 1)
	require(t, errors.Is(e, ErrNotFinite), e)
}

type replayCapture struct {
	*testing.T
	message string
}

func (c *replayCapture) Errorf(format string, args ...any) { c.message = fmt.Sprintf(format, args...) }

func TestReplayRejectsWrongResult(t *testing.T) {
	c := &replayCapture{T: t}
	replay3(c, "euler_load", func(e, i, l float64) (float64, error) { p, err := EulerLoad(e, i, l); return p * (1 + 1e-6), err })
	require(t, strings.HasPrefix(c.message, "failed rows"), c.message)
}
