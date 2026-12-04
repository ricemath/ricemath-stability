Implement the authorized MATLAB gateway, generated wrappers, and gate integration.
Read the plan and C API first, then write failing Octave tests before implementation.
Keep generated artifacts reproducible and limit changes to the named task paths.
Validate with focused checks and the full repository gate; record available-tool limits.
Tests written first; base Octave run fails as expected because wrappers and native results are absent. Original header has 21 calculation names (42 precision exports), despite the packet saying 40; later C exports remain excluded.
Generator, gateway, wrappers and gate additions are written. Python lint passes; miss_hit corrected one indentation. Installed mh_style/mh_lint do not accept --ci, so only mh_metric uses its supported --ci switch. Next: compile and native-bit tests.
Strict gcc exposed Octave signed-size differences and const struct-key API; corrected both and bounded generated output counts for the analyzer. Full gate is running; focused C lint runs independently.
Focused gcc passes. Clang analyzer required bounded loops at every output access; fixed without lint exceptions. Cppcheck encounters an Octave builtin macro and is being checked with a compiler-builtin definition. Full gate is still building tests.
Generated hand-edit probe passes with a unified diff, restored afterward. Native-bit test exposed assumed wasm IDs; replaced assumptions with names parsed from its declared table so later additions do not invalidate the selected cases.
All four focused Octave tests pass in both precisions. Cppcheck does not support -isystem (it treated the header directory as source input); switched its include argument to -I while GCC/Clang retain -isystem. This avoids scanning external source trees.
GCC, clang-tidy and cppcheck now pass for the gateway. Froze the base function names explicitly so removed functions fail generation and newly inserted exports stay out of scope. Full gate has passed Rust/C steps and reached Go lint.
MATLAB timings: generation 0.211 s, miss_hit 3.325 s, C lint 19.186 s. Full gate stopped at existing Go staticcheck cache outside writable roots; rerun with XDG_CACHE_HOME under target, without changing any existing gate step.
MATLAB build/tests took 4.828 s and passed; all optional-tool SKIPPED paths were simulated successfully. No base function signature changes; base header has 21 names, and 19 later C functions are intentionally excluded.
