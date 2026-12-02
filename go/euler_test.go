package stability

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"
)

func value[T any](v T, err error) T {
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
	require(t, abs(got-want) <= bound, got, want, bound)
}
func errorOf[T any](_ T, err error) error { return err }
func TestEulerReplay(t *testing.T) {
	eulerReplay[float64](t, []int{4, 3, 3})
	eulerReplay[float32](t, []int{5, 4, 3})
}

func eulerReplay[T Float](t *testing.T, counts []int) {
	for j, r := range []replayReport{replay3(t, "euler_load", EulerLoad[T]), replay2(t, "euler_stress", EulerStress[T]), replay2(t, "euler_slenderness", EulerSlenderness[T])} {
		require(t, r.Rows == []int{12, 25, 9}[j] && r.ErrorRows == counts[j], r)
	}
	f, s := replay4(t, "foundation", "euler_load_foundation", EulerLoadFoundation[T]), replay7(t, "stepped_column", "stepped_column_factor", SteppedColumnFactor[T])
	require(t, f.Rows == 17 && f.ErrorRows == 5 && s.Rows == 26 && s.ErrorRows == 8, f, s)
}

func TestEulerSlendernessInvertsStress(t *testing.T) {
	for _, s := range []float64{1, 100, 250, 1e4} {
		near(t, value(EulerStress(2e5, value(EulerSlenderness(2e5, s)))), s, 4*epsilon[float64]()*s)
	}
}

func TestEulerLoadLengthAndArea(t *testing.T) {
	p, s := value(EulerLoad(2e5, 1e6, 3000.0)), value(EulerStress(float32(2e5), 50))
	near(t, p, 4*value(EulerLoad(2e5, 1e6, 6000.0)), 4*epsilon[float64]()*p)
	near(t, s, 4*value(EulerStress(float32(2e5), 100)), 4*epsilon[float32]()*s)
	near(t, value(EulerLoad(3.0, 1.0, 10.0)), 4*value(EulerStress(3.0, 20.0)), 1e-15)
}

func TestEulerLoadFoundationProperties(t *testing.T) {
	z, low, high, long := value(EulerLoadFoundation(200e9, 8e-6, 4.0, 0)), value(EulerLoadFoundation(200e9, 8e-6, 4.0, 1e5)), value(EulerLoadFoundation(200e9, 8e-6, 4.0, 1e6)), value(EulerLoadFoundation(200e9, 8e-6, 1e8, 1e6))
	limit := 2 * math.Sqrt(1e6*200e9*8e-6)
	require(t, z == [2]float64{value(EulerLoad(200e9, 8e-6, 4.0)), 1} && high[0] >= low[0] && long[0] >= limit*(1-1e-12) && math.Abs(long[0]-limit)/limit < 1e-7, z, low, high, long)
	for j, name := range []string{"e", "i", "l", "k_f"} {
		v := []float64{1, 1, 1, 0}
		v[j] = -1
		require(t, errorMatches("InvalidInput:"+name, errorOf(EulerLoadFoundation(v[0], v[1], v[2], v[3]))), name)
	}
	require(t, errors.Is(errorOf(EulerLoadFoundation(float32(1e30), float32(1e30), 1, 0)), ErrNotFinite), "foundation overflow")
}

func TestSteppedColumnFactorProperties(t *testing.T) {
	steppedProperties[float64](t)
	steppedProperties[float32](t)
}

func steppedProperties[T Float](t *testing.T) {
	for _, split := range []float64{0.25, 1, 4} {
		p, q := value(SteppedColumnFactor(T(200), T(3), T(split), T(1), T(3), T(1), T(1))), value(EulerLoad(T(200), T(3), T(2*(split+1))))
		near(t, p, q, 16*epsilon[T]()*q)
	}
	base := value(SteppedColumnFactor(T(200), T(1), T(1), T(1), T(1), T(1), T(0.2)))
	require(t, value(SteppedColumnFactor(T(200), T(2), T(1), T(1), T(1), T(1), T(0.2))) > base && value(SteppedColumnFactor(T(200), T(1), T(1), T(1), T(2), T(1), T(0.2))) > base, "stiffness monotonicity")
	for j, name := range []string{"e", "i1", "l1", "n1", "i2", "l2", "n2"} {
		for _, bad := range []T{0, -1, T(math.NaN()), T(math.Inf(1))} {
			v := []T{1, 1, 1, 1, 1, 1, 1}
			v[j] = bad
			require(t, errorMatches("InvalidInput:"+name, errorOf(SteppedColumnFactor(v[0], v[1], v[2], v[3], v[4], v[5], v[6]))), name, bad)
		}
	}
}

func TestEulerLoadInputs(t *testing.T) {
	for name, err := range map[string]error{"e": errorOf(EulerLoad(0.0, 0.0, 0.0)), "i": errorOf(EulerLoad(1.0, math.NaN(), 0.0)), "l_eff": errorOf(EulerLoad(float32(1), float32(1), -1)), "slenderness": errorOf(EulerStress(1.0, math.Inf(1))), "stress": errorOf(EulerSlenderness(1.0, 0.0))} {
		require(t, errorMatches("InvalidInput:"+name, err), err, name)
	}
	require(t, errors.Is(errorOf(EulerLoad(float32(1e30), float32(1e30), 1)), ErrNotFinite), "load overflow")
}

type replayCapture struct {
	*testing.T
	message string
	calls   int
}

func (c *replayCapture) Errorf(format string, args ...any) {
	c.calls++
	c.message = fmt.Sprintf(format, args...)
}

func TestReplayRejectsWrongResult(t *testing.T) {
	for _, factor := range []float64{1 + 1e-6, 1 + 0x1p-40} {
		c := &replayCapture{T: t}
		report := replay3(c, "euler_load", func(e, i, l float64) (float64, error) { p, err := EulerLoad(e, i, l); return p * factor, err })
		require(t, c.calls == 1 && strings.HasPrefix(c.message, "failed rows") && report.Rows == 12 && report.Worst > 16, c.message, report)
	}
}

func TestReplayRejectsMissingRowsAndValues(t *testing.T) {
	for _, name := range []string{"absent", "euler_load"} {
		c := &replayCapture{T: t}
		replay[float64](c, "cases", name, "-", func([]float64) ([]float64, error) { return nil, nil })
		require(t, c.calls == 1 && strings.HasPrefix(c.message, "failed rows"), c.message)
	}
}
