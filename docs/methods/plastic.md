# Methods of the functions of `plastic`

What each public function calculates, the steps the code does, the range and the source. Units: lengths in one unit chosen by the caller.

## polygon_plastic

The local origin is the first vertex. For a line, the area and first moment of the part of the polygon on one side are boundary integrals over the parts of the edges on that side. Each equal-area line (x and y) is found by bisection to the last bits; the plastic moduli follow from the first moments about it. Errors: those of `polygon`, plus no convergence.

