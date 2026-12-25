package stability_test

import (
	"fmt"

	stability "ricemath.com/stability"
)

// The plain call and the uncertain call side by side. The code between the
// markers is the code of the section "Uncertainty" of docs/go.md.
func ExampleEulerLoadU() {
	// uncertainty-docs:start
	// Plain call: the value only.
	plain, err := stability.EulerLoad(200e9, 8e-6, 4.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	// Uncertain call: E has a standard deviation of 1 %; I and the length are exact.
	e, err := stability.NewMeasured(200e9, 2e9)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	r, err := stability.EulerLoadU(e, stability.Exact(8e-6), stability.Exact(4.0))
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("plain: %.10g N\n", plain)
	fmt.Printf("uncertain: %.10g N, std_dev %.10g N\n", r.Value, r.StdDev)
	// uncertainty-docs:end

	// Output:
	// plain: 986960.4401 N
	// uncertain: 986960.4401 N, std_dev 9869.604401 N
}
