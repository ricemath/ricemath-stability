//go:build cgo

package stabilitycgo

import (
	"errors"
	"fmt"
	"math"
	"reflect"
	"strconv"
	"strings"
	"sync"
	"testing"

	stability "github.com/ricemath/ricemath-stability-rust/go"
	"github.com/ricemath/ricemath-stability-rust/go/internal/fixture"
)

// entry holds the pure Go and cgo functions of one Rust function, for both precisions.
type entry struct {
	name        string
	go64, cgo64 any
	go32, cgo32 any
}

var table = []entry{
	{"euler_load", stability.EulerLoad[float64], EulerLoad, stability.EulerLoad[float32], EulerLoadF32},
	{"euler_stress", stability.EulerStress[float64], EulerStress, stability.EulerStress[float32], EulerStressF32},
	{"euler_slenderness", stability.EulerSlenderness[float64], EulerSlenderness, stability.EulerSlenderness[float32], EulerSlendernessF32},
	{"secant_max_stress", stability.SecantMaxStress[float64], SecantMaxStress, stability.SecantMaxStress[float32], SecantMaxStressF32},
	{"secant_yield_stress", stability.SecantYieldStress[float64], SecantYieldStress, stability.SecantYieldStress[float32], SecantYieldStressF32},
	{"johnson_transition", stability.JohnsonTransition[float64], JohnsonTransition, stability.JohnsonTransition[float32], JohnsonTransitionF32},
	{"johnson_stress", stability.JohnsonStress[float64], JohnsonStress, stability.JohnsonStress[float32], JohnsonStressF32},
	{"rankine_stress", stability.RankineStress[float64], RankineStress, stability.RankineStress[float32], RankineStressF32},
	{"k_braced", stability.KBraced[float64], KBraced, stability.KBraced[float32], KBracedF32},
	{"k_sway", stability.KSway[float64], KSway, stability.KSway[float32], KSwayF32},
	{"torsional_load", stability.TorsionalLoad[float64], TorsionalLoad, stability.TorsionalLoad[float32], TorsionalLoadF32},
	{"flexural_torsional_symmetric", stability.FlexuralTorsionalSymmetric[float64], FlexuralTorsionalSymmetric, stability.FlexuralTorsionalSymmetric[float32], FlexuralTorsionalSymmetricF32},
	{"flexural_torsional_load", stability.FlexuralTorsionalLoad[float64], FlexuralTorsionalLoad, stability.FlexuralTorsionalLoad[float32], FlexuralTorsionalLoadF32},
	{"ltb_moment", stability.LtbMoment[float64], LtbMoment, stability.LtbMoment[float32], LtbMomentF32},
	{"ltb_length", stability.LtbLength[float64], LtbLength, stability.LtbLength[float32], LtbLengthF32},
	{"plate_k_compression", stability.PlateKCompression[float64], PlateKCompression, stability.PlateKCompression[float32], PlateKCompressionF32},
	{"plate_k_biaxial", stability.PlateKBiaxial[float64], PlateKBiaxial, stability.PlateKBiaxial[float32], PlateKBiaxialF32},
	{"plate_critical_stress", stability.PlateCriticalStress[float64], PlateCriticalStress, stability.PlateCriticalStress[float32], PlateCriticalStressF32},
	{"amplification_uniform_load", stability.AmplificationUniformLoad[float64], AmplificationUniformLoad, stability.AmplificationUniformLoad[float32], AmplificationUniformLoadF32},
	{"amplification_point_load", stability.AmplificationPointLoad[float64], AmplificationPointLoad, stability.AmplificationPointLoad[float32], AmplificationPointLoadF32},
	{"amplification_end_moments", stability.AmplificationEndMoments[float64], AmplificationEndMoments, stability.AmplificationEndMoments[float32], AmplificationEndMomentsF32},
}

// adapt wraps a function of any arity and either precision as a function of float64 slices.
func adapt(f any) func([]float64) ([]float64, error) {
	v := reflect.ValueOf(f)
	arg := v.Type().In(0)
	return func(a []float64) ([]float64, error) {
		in := make([]reflect.Value, len(a))
		for j, x := range a {
			in[j] = reflect.ValueOf(x).Convert(arg)
		}
		res := v.Call(in)
		errValue := res[1].Interface()
		err, ok := errValue.(error)
		if errValue != nil && !ok {
			return nil, fmt.Errorf("unexpected error result of type %T", errValue)
		}
		if res[0].Kind() != reflect.Array {
			return []float64{res[0].Convert(reflect.TypeOf(0.0)).Float()}, err
		}
		out := make([]float64, res[0].Len())
		for j := range out {
			out[j] = res[0].Index(j).Float()
		}
		return out, err
	}
}

// kind names the error kind, with the input name for an invalid input.
func kind(err error) string {
	var input *stability.InvalidInputError
	switch {
	case err == nil:
		return "none"
	case errors.As(err, &input):
		return "invalid " + input.Name
	case errors.Is(err, stability.ErrNotFinite):
		return "not finite"
	case errors.Is(err, stability.ErrNotConverged):
		return "not converged"
	}
	return "other: " + err.Error()
}

func parse(t testing.TB, s string) float64 {
	t.Helper()
	v, _, err := fixture.Float(s)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func agreement(t *testing.T, file string, eps float64, pick func(entry) (any, any)) {
	t.Helper()
	rows, err := fixture.Read(file)
	if err != nil {
		t.Fatal(err)
	}
	funcs := map[string][2]func([]float64) ([]float64, error){}
	for _, e := range table {
		a, b := pick(e)
		funcs[e.name] = [2]func([]float64) ([]float64, error){adapt(a), adapt(b)}
	}
	seen := map[string]int{}
	equal, values := 0, 0
	for _, c := range rows.Rows {
		f, ok := funcs[c[0]]
		if !ok || c[1] != "-" {
			continue
		}
		seen[c[0]]++
		args, err := fixture.Floats(c[3], ",")
		if err != nil {
			t.Fatal(err)
		}
		gv, gerr := f[0](args)
		cv, cerr := f[1](args)
		at := fmt.Sprintf("%s %s", c[0], c[2])
		if kind(gerr) != kind(cerr) {
			t.Errorf("%s: pure Go %q, cgo %q", at, kind(gerr), kind(cerr))
			continue
		}
		if gerr != nil || c[5] != "-" {
			continue
		}
		index, err := strconv.Atoi(c[4])
		if err != nil {
			t.Fatal(err)
		}
		if index < 0 || index >= len(gv) || index >= len(cv) {
			t.Fatalf("%s: result index %d out of range", at, index)
		}
		o, scale, k := parse(t, c[6]), parse(t, c[7]), parse(t, c[8])
		bound := k * eps * scale
		values++
		if math.Abs(gv[index]-o) > bound || math.Abs(cv[index]-o) > bound || math.Abs(gv[index]-cv[index]) > 2*bound {
			t.Errorf("%s: pure Go %g cgo %g oracle %g bound %g", at, gv[index], cv[index], o, bound)
		}
		if math.Float64bits(gv[index]) == math.Float64bits(cv[index]) {
			equal++
		}
	}
	for _, e := range table {
		if seen[e.name] == 0 {
			t.Errorf("no rows of %s", e.name)
		}
	}
	t.Logf("%s: %d value rows, %d with equal bits", file, values, equal)
}

func TestCgoAndPureGoAgreeOnCases(t *testing.T) {
	agreement(t, "../../tests/fixtures/cases.tsv", 0x1p-52, func(e entry) (any, any) { return e.go64, e.cgo64 })
}

func TestCgoAndPureGoAgreeOnCasesFloat32(t *testing.T) {
	agreement(t, "../../tests/fixtures/cases_f32.tsv", 0x1p-23, func(e entry) (any, any) { return e.go32, e.cgo32 })
}

func TestInvalidInputGivesTheTypeAndNameOfPackageStability(t *testing.T) {
	_, err := EulerLoad(2e5, 1e7, -1)
	var input *stability.InvalidInputError
	if !errors.As(err, &input) || input.Name != "l_eff" || !errors.Is(err, stability.ErrInvalidInput) {
		t.Fatalf("got %v", err)
	}
	if _, err = KBraced(math.NaN(), 1); kind(err) != "invalid ga" {
		t.Fatalf("got %v", err)
	}
	if _, err = EulerLoadF32(2e5, 1e7, 0); kind(err) != "invalid l_eff" {
		t.Fatalf("got %v", err)
	}
	if _, err = SecantMaxStress(1e12, 2e5, 100, 0.1); err == nil {
		t.Fatal("no error for a stress above the Euler stress")
	}
}

func TestStatusWithoutPositionNamesTheStatus(t *testing.T) {
	var d detail
	for code, want := range map[status]string{4: "null_pointer", 5: "panic", 6: "unknown_error"} {
		if err := fail(code, &d, ""); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("status %d: got %v, want text %q", code, err, want)
		}
	}
}

func TestEightGoroutinesGetTheResultOfTheirOwnCall(t *testing.T) {
	inputs := [3]string{"e", "i", "l_eff"}
	var wg sync.WaitGroup
	for g := 0; g < 8; g++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for n := 0; n < 400; n++ {
				args := [3]float64{2e5 * float64(g+1), 1e6 * float64(n%7+1), 3000 + float64(g)}
				bad := (g+n)%2 == 1
				at := g % 3
				if bad {
					args[at] = -args[at]
				}
				got, err := EulerLoad(args[0], args[1], args[2])
				want, wantErr := stability.EulerLoad(args[0], args[1], args[2])
				if bad {
					if kind(err) != "invalid "+inputs[at] || kind(wantErr) != kind(err) {
						t.Errorf("goroutine %d call %d: got %v", g, n, err)
					}
				} else if err != nil || math.Abs(got-want) > 1e-12*want {
					t.Errorf("goroutine %d call %d: got %g, %v want %g", g, n, got, err, want)
				}
			}
		}()
	}
	wg.Wait()
}

func firstGood(b *testing.B, name string) []float64 {
	b.Helper()
	rows, err := fixture.Read("../../tests/fixtures/cases.tsv")
	if err != nil {
		b.Fatal(err)
	}
	for _, c := range rows.Rows {
		if c[0] == name && c[1] == "-" && c[5] == "-" {
			args, err := fixture.Floats(c[3], ",")
			if err != nil {
				b.Fatal(err)
			}
			return args
		}
	}
	b.Fatalf("no good row of %s", name)
	return nil
}

func BenchmarkEulerLoadGo(b *testing.B) {
	a := firstGood(b, "euler_load")
	for b.Loop() {
		if _, err := stability.EulerLoad(a[0], a[1], a[2]); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkEulerLoadCgo(b *testing.B) {
	a := firstGood(b, "euler_load")
	for b.Loop() {
		if _, err := EulerLoad(a[0], a[1], a[2]); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkPlateKCompressionGo(b *testing.B) {
	a := firstGood(b, "plate_k_compression")
	for b.Loop() {
		if _, err := stability.PlateKCompression(a[0]); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkPlateKCompressionCgo(b *testing.B) {
	a := firstGood(b, "plate_k_compression")
	for b.Loop() {
		if _, err := PlateKCompression(a[0]); err != nil {
			b.Fatal(err)
		}
	}
}
