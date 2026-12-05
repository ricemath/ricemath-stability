Previously uncaught: 19; killed by this row: 6; equivalent: 13.

Locations below use the production line numbers in the supplied mutation list.
Production code and reference fixtures remain unchanged.

| Location | Mutation | Observable result or equivalence reason |
|---|---|---|
| johnson.rs:261 | `target * e` to `target + e` | Killed: the exact stress 25 example puts the mutated upper bracket below the root. |
| plate.rs:264 | `/` to `*` | Killed: the large-mode neighbourhood test detects a different selected coefficient or earlier rounded tie. |
| plate.rs:269 | `>` to `>=` | One extra narrowing of a width-256 interval retains the same minimum. |
| plate.rs:274 | `+` to `*` | Killed: the large-mode neighbourhood test detects a changed rounded minimum or tie selection. |
| plate.rs:274 | `+` to `-` | Killed: the large-mode neighbourhood test detects a changed rounded minimum or tie selection. |
| plate.rs:278 | `+` to `*` | Starting at `lo` repeats the already successful first candidate before scanning its successors. |
| plate.rs:354 | `==` to `!=` | Selecting `hi` on the second sample brackets the same lowest root directly instead of using the geometric samples. |
| plate.rs:359, first comparison | `<` to `<=` | The earlier `fp == 0` return excludes equality here. |
| plate.rs:359, first comparison | `<` to `==` | The supported lowest free-edge root crosses from positive to negative, so the negative-to-positive alternative is unused. |
| plate.rs:359, second comparison | `>` to `==` | The supported lowest root uses the positive-to-negative alternative. |
| plate.rs:359, second comparison | `>` to `>=` | A zero current residual returns the same sample through bisection or the next iteration's zero check. |
| plate.rs:359, third comparison | `>` to `>=` | The earlier `fp == 0` return excludes equality here. |
| plate.rs:359, fourth comparison | `<` to `<=` | A zero current residual returns the same sample through bisection or the next iteration's zero check. |
| plate.rs:360 | `<` to `<=` | The earlier zero return excludes equality before the sign is chosen. |
| plate.rs:360 | `<` to `==` | The supported lowest root has positive `fp`, so both expressions select minus one. |
| plate.rs:362 | `*` to `/` | Killed: `sign / residual` reverses residual magnitudes and chooses the wrong adjacent float, caught by the rounded f32 oracle. |
| secant.rs:254 | `>` to `>=` | Killed: the boundary between the endpoint and interior maximum exposes rounding in the interior expression. |
| solve.rs:51, first comparison | `<` to `<=` | Both signed zeros have already returned at the first endpoint check. |
| solve.rs:51, second comparison | `>` to `>=` | Both signed zeros have already returned at the second endpoint check. |

The search-equivalence claims concern the supported lowest-root search; survival alone
is not a proof for all floating-point inputs, particularly exact zero at the last sample
and multiple rounded zero residuals.

Timeout audit: neither clamped loop has an iteration counter; each inner eigenvalue
bisection has the separate `MAX_STEPS = 2200` limit, which cannot stop an outer loop.

| Location | Mutation | Does a limit stop the outer loop? |
|---|---|---|
| plate.rs:269 | `hi - lo` to `hi + lo` | No: the test can remain true after the interval stops shrinking. |
| plate.rs:269 | `hi - lo` to `hi / lo` | No fixed iteration cap: the ratio skips narrowing and the finite scan can take enormous numbers of steps. |
| plate.rs:269 | `>` to `<` | No: a collapsed interval can continue to satisfy the inverted condition. |
| plate.rs:269 | `>` to `==` | No fixed iteration cap: a wide interval skips narrowing and leaves an enormous finite scan. |
| plate.rs:270 | `hi - lo` to `hi + lo` | No: the midpoint can leave the interval and cease making progress. |
| plate.rs:270 | `hi - lo` to `hi / lo` | No fixed iteration cap: narrowing can advance by only one representable mode per iteration. |
| plate.rs:270 | `*` to `+` | No: the rounded midpoint can equal `hi`, leaving the interval unchanged. |
| plate.rs:282 | `+` to `*` | No: multiplying the mode by one repeats it forever while it lies inside the interval. |

Tests: `tests/mutants_3_plate_solve.rs`, `plate::tests` and `solve::tests`.
The exhaustive clamped test compares candidate eigenvalues without duplicating their formula;
the tangent-modulus test uses an exact mathematical strain calculation.

Production issue found during boundary investigation (not changed): `plate.rs:356`
accepts an underflowed f32 residual as an exact root for `alpha = 1e15`, `nu = 0.3`.
The first sampled coefficient is below `1e-28`, whereas the existing long-plate fixture
and documented limit are of order one; residual rounding has erased the eigen-equation.
No regression test asserts that incorrect coefficient as desirable behavior.

Verification: the first full pass tested 504 mutants (325 caught, 154 unviable,
17 missed, eight timeouts). The final `--iterate` pass skipped those caught or
unviable and tested all 25 remaining mutations: six caught, 11 missed and eight
timeouts. Every remaining MISSED entry is in the table above. The two historical
solver comparisons were unviable in the full run; their equivalence follows from
the endpoint returns, also checked for both signed zeros by the new solver test.

Gate validation: all stages through XLL compilation and lints pass with writable
`XDG_CACHE_HOME` and `GOLANGCI_LINT_CACHE` under `target/`. The final Wine harness
cannot start: `wineserver` attempts to create `/run/user/1000/wine/server-...` on a
read-only filesystem, including with `XDG_RUNTIME_DIR` and `TMPDIR` redirected.
The gate therefore exits 1 before `GATE GREEN`; no gate or system files were changed.
The focused Rust unit and integration tests pass (the unit suite takes 0.15 seconds,
and the integration suite less than 0.01 seconds).
The separate `--cap-lints true` solver endpoint run confirms both historical
comparison mutants survive; the earlier endpoint checks make their equality cases
unreachable. Focused tests also pass without default features (0.40 seconds for
the unit suite, less than 0.01 seconds for the integration suite).
