Implement the LTB moment and span inverse using the prescribed module mathematics.
Read the repository plan, provenance, seed helpers, and replay conventions first.
Add replay and mechanics tests and demonstrate that the missing API fails to compile.
Limit implementation edits to the LTB module, test, and spec; run the declared gate.
The new replay and property tests failed with unresolved LTB imports, proving the base failure; implemented both formulas and ordered input checks next.
All six focused tests passed, including both float replay counts and mechanics properties; the gate has passed lint, default/no_std host tests, and documentation checks.
Completed: tools/gate.sh exited 0 with GATE GREEN, including the microcontroller no_std build; fixture checks and diff whitespace checks passed, and no protected implementation path changed.
