I will inspect the plan, scope table, and existing uncertainty work before changing code.
I will preserve plain numerical calls and implement uncertainty using exact derivatives.
I will begin with failing Rust coverage, run focused checks, and run the declared project gate.
I will record blockers and verified outcomes here as the work proceeds.
The base has plain API pins and the generated scope table, with no uncertainty module. Added contract tests first; they fail because the new public module and Euler forms do not exist.
Implemented shared measured/result/error types, correlation factorization, and four Euler derivative forms. Focused compilation found a test type inference issue and one clippy warning; both were corrected. Foundation crossings are next.
- 2026-12-23T10:46:04Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: docs/worker-notes/demand-a3bafcc9a0554e6d8d4bd9d0c647cb7d.md, src/euler.rs, src/lib.rs, src/uncertain.rs, tests/uncertain.rs.
The initial three focused contracts pass. All Euler forms are implemented; shared covariance and Euler source pass library clippy. The first full gate reached spec checking and correctly rejected the new items until their specifications are added.
Added foundation load/mode fields with separate availability and full-side covariance comparisons. Added the independent 50-digit Euler reference generator; it differentiates specification formulas without calling or reading Rust. Building replay and Monte Carlo coverage next.
Six focused tests now pass in 0.20 seconds: 30 high-precision reference rows, five Monte Carlo functions, linked covariance, and both-sided foundation corners/jumps. Added specifications and regenerated the source inventory. Secant and alignment remain unwritten.
Extended coverage to every Euler input limit and invalid deviation, all existing Euler fixture rows in both precisions, and ignored overflowing derivatives of exact inputs. Added the user-page uncertainty section and package specifications; proceeding through complete gate checks.
The expanded suite caught a mistaken extreme test setup: its derivative was still finite. Increased its inertia to actually overflow the unused derivative. Tightened PSD rejection to reject negative Cholesky residuals, added core error traits, and corrected oracle import ordering.
