# Methods of the functions of `uncertain`

What each public function calculates, the steps the code does, the range and the source. Units: lengths in one unit chosen by the caller.

## Measured::new

Stores a value and a standard deviation. The standard deviation must be finite and `>= 0`, else `UncertainError::BadStdDev`. A standard deviation of 0 is an exact input.

## Measured::exact

Returns a `Measured` with the given value and standard deviation 0.

## Measured accessors

`value` and `std_dev` return the stored fields.

