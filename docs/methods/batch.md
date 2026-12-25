# Methods of src/batch.rs

Written by hand from the code. A function with a Definition or Derivation line is complete; the others stay in the gap list until a source is read. The plain function names the method of its `_u`, `_propagate` and `_batch` forms.

## batch_kernel

**What it calculates.** The name of the SIMD kernel in use.

**Equation.** No equation.

**Steps of the code.** Returns the name from the SIMD module ("avx2" or "neon" when the feature and the CPU allow, else "scalar").

**Range and errors.** No input; no error.

**Definition.** The result is the name of the kernel: a definition, no source needed.

## batch_force_scalar

**What it calculates.** Switches the scalar path on or off (test helper).

**Equation.** No equation.

**Steps of the code.** Stores the flag in the SIMD module.

**Range and errors.** No error.

**Definition.** The function stores a flag: a simple helper.
