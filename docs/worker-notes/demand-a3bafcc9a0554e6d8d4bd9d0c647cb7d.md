I will inspect the plan, scope table, and existing uncertainty work before changing code.
I will preserve plain numerical calls and implement uncertainty using exact derivatives.
I will begin with failing Rust coverage, run focused checks, and run the declared project gate.
I will record blockers and verified outcomes here as the work proceeds.
The base has plain API pins and the generated scope table, with no uncertainty module. Added contract tests first; they fail because the new public module and Euler forms do not exist.
Implemented shared measured/result/error types, correlation factorization, and four Euler derivative forms. Focused compilation found a test type inference issue and one clippy warning; both were corrected. Foundation crossings are next.
