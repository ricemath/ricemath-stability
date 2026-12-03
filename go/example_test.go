package stability_test

import (
	"errors"
	"fmt"

	stability "github.com/ricemath/ricemath-stability-rust/go"
)

func ExampleEulerLoad() {
	// docs:start
	// Use N and m: E is in N/m², I in m⁴, and effective length in m.
	load, err := stability.EulerLoad(200e9, 8e-6, 4.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("euler_load: %.10g N\n", load)
	// docs:end

	// Output:
	// euler_load: 986960.4401 N
}

func ExampleSecantMaxStress() {
	stress, err := stability.SecantMaxStress(0.0, 200000.0, 20.0, 0.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("secant_max_stress: %.10g\n", stress)
	// Output:
	// secant_max_stress: 0
}

func ExampleKBraced() {
	k, err := stability.KBraced(1e-6, 1e-6)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("k_braced: %.10g\n", k)
	// Output:
	// k_braced: 0.5000005
}

func ExampleAmplificationUniformLoad() {
	factor, err := stability.AmplificationUniformLoad(0.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("amplification_uniform_load: %.10g\n", factor)
	// Output:
	// amplification_uniform_load: 1
}

func Example_errors() {
	// docs:start
	_, err := stability.EulerLoad(0.0, 1.0, 1.0)
	fmt.Printf("invalid input: %t\n", errors.Is(err, stability.ErrInvalidInput))
	var input *stability.InvalidInputError
	if errors.As(err, &input) {
		fmt.Printf("argument: %s\n", input.Name)
		fmt.Printf("error: %s\n", input)
	}
	// docs:end

	// Output:
	// invalid input: true
	// argument: e
	// error: invalid input e: must be finite and greater than 0
}
