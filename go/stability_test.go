package stability

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-stability-rust/go/internal/fixture"
)

func TestVersion(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(data), "\nversion = \""+Version+"\"\n") {
		t.Fatal("version differs from Cargo.toml")
	}
	data, err = os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(data) != "module github.com/ricemath/ricemath-stability-rust/go\n\ngo 1.24\n" {
		t.Fatal("unexpected module definition")
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum: %v", err)
	}
}

func TestErrors(t *testing.T) {
	cases := []struct {
		err      error
		sentinel error
		text     string
	}{
		{&InvalidInputError{Name: "e", Reason: "must be finite"}, ErrInvalidInput, "invalid input e: must be finite"},
		{&NotFiniteError{}, ErrNotFinite, "the result is not finite in the type"},
		{&NotConvergedError{Steps: 9}, ErrNotConverged, "no convergence after 9 steps"},
	}
	for _, c := range cases {
		wrapped := fmt.Errorf("wrapped: %w", c.err)
		if c.err.Error() != c.text {
			t.Errorf("text: %s", c.err)
		}
		for _, target := range []error{ErrInvalidInput, ErrNotFinite, ErrNotConverged, errors.New("other")} {
			if errors.Is(wrapped, target) != (target == c.sentinel) {
				t.Errorf("Is(%v, %v)", wrapped, target)
			}
		}
		switch original := c.err.(type) {
		case *InvalidInputError:
			var got *InvalidInputError
			if !errors.As(wrapped, &got) || *got != *original {
				t.Fatal("invalid input fields")
			}
		case *NotFiniteError:
			var got *NotFiniteError
			if !errors.As(wrapped, &got) {
				t.Fatal("not finite type")
			}
		case *NotConvergedError:
			var got *NotConvergedError
			if !errors.As(wrapped, &got) || got.Steps != original.Steps {
				t.Fatal("convergence steps")
			}
		}
	}
}

func TestFixtureTables(t *testing.T) {
	columns := strings.Split("function method case args index error o scale k x", " ")
	for _, c := range []struct {
		name string
		rows int
	}{{"cases.tsv", 656}, {"cases_f32.tsv", 655}} {
		table, err := fixture.Read("../tests/fixtures/" + c.name)
		if err != nil {
			t.Fatal(err)
		}
		if len(table.Rows) != c.rows || !reflect.DeepEqual(table.Columns, columns) {
			t.Fatalf("%s: unexpected table", c.name)
		}
		for i, name := range columns {
			if table.Col(name) != i {
				t.Errorf("column %s", name)
			}
		}
		if table.Col("absent") != -1 {
			t.Fatal("absent column found")
		}
	}
}

func TestFixtureReadEdges(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, c := range []struct {
		data string
		fail bool
	}{
		{"# comment\na\tb\n1\t2\n", false},
		{"a\tb\n1\n", true},
		{"a\tb\n1\t2\t3\n", true},
		{"", true},
		{"# comment only\n", true},
	} {
		if err := os.WriteFile(path, []byte(c.data), 0o600); err != nil {
			t.Fatal(err)
		}
		table, err := fixture.Read(path)
		if (err != nil) != c.fail {
			t.Fatalf("Read(%q): %v", c.data, err)
		}
		if !c.fail && !reflect.DeepEqual(table.Rows, [][]string{{"1", "2"}}) {
			t.Fatal("row values")
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "missing")); err == nil {
		t.Fatal("missing file accepted")
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, c := range []struct {
		field string
		want  float64
		ok    bool
	}{
		{"-", 0, false},
		{"1.25", 1.25, true},
		{"nan", math.NaN(), true},
		{"inf", math.Inf(1), true},
		{"-inf", math.Inf(-1), true},
	} {
		got, ok, err := fixture.Float(c.field)
		if err != nil || ok != c.ok || (got != c.want && !(math.IsNaN(got) && math.IsNaN(c.want))) {
			t.Errorf("Float(%s): %v, %v, %v", c.field, got, ok, err)
		}
	}
	if _, _, err := fixture.Float("bad"); err == nil {
		t.Fatal("invalid float accepted")
	}
	got, err := fixture.Floats("1.25;-2", ";")
	if err != nil || !reflect.DeepEqual(got, []float64{1.25, -2}) {
		t.Fatalf("list: %v, %v", got, err)
	}
	if got, err := fixture.Floats("-", ","); err != nil || len(got) != 0 {
		t.Fatal("missing list")
	}
	for _, field := range []string{"bad", "1,-", "1,", ""} {
		if _, err := fixture.Floats(field, ","); err == nil {
			t.Errorf("invalid list %q accepted", field)
		}
	}
}
