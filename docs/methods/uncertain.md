# Methods of src/uncertain.rs

Written by hand from the code. A function with a Definition or Derivation line is complete; the others stay in the gap list until a source is read. The plain function names the method of its `_u`, `_propagate` and `_batch` forms.

## Measured::new

**What it calculates.** A measured number from a value and a standard deviation.

**Equation.** No equation.

**Steps of the code.** Fails when the standard deviation is not finite or is negative; else stores both.

**Range and errors.** `UncertainError::BadStdDev`.

**Definition.** A constructor with one check: a simple helper.

## Measured::exact

**What it calculates.** A measured number with standard deviation 0.

**Equation.** No equation.

**Steps of the code.** Stores the value and zero.

**Range and errors.** No error.

**Definition.** A constructor: a simple helper.

## Measured::*

**What it calculates.** The accessors `Measured::value` and `Measured::std_dev`.

**Equation.** No equation.

**Steps of the code.** Each returns the stored field.

**Range and errors.** No error.

**Definition.** Accessors: simple helpers.
