Implement the C API documentation and runnable example within the six named task paths.
Read the declared plan, provenance and C boundary before describing its behavior.
Add a gate comparison for static and shared examples, verify a deliberate mismatch, then restore output.
Run the project gate and record verification and added step time for the launcher commit.
The new gate step failed before the example existed, as intended; the static example now builds and its output was captured. Drafted the API reference from the current header and error mapping; checking the README heading before inserting its section.
Static and shared example outputs match the captured document block; added gate step measured 0.46 seconds. Deliberately changed one expected number: step failed with diff; restored correct output. Simulated missing cc: exact SKIPPED message and GATE GREEN. README insertion precedes the existing Citations and licence heading, preserving it.
Full gate has passed C lint v1, including the new example, and reached Rust tests. Reviewed the six task changes against the initial checkout; existing gate steps are preserved and the example has 31 lines.
The full gate passed default and no_std host tests and doctests; documentation generation is running. No core, fixture, generated-header or existing C-test changes were needed.
Finished: tools/gate.sh exited 0 with last line GATE GREEN; static/shared documented outputs passed. Diff whitespace check passed, the scoped diff preserves existing gate steps, and the API table contains all 21 functions. Launcher commit evidence: expected-number mutation failed with diff and was restored; added example step elapsed 0.46 seconds; missing-cc branch passed simulation. No git writes were run.
Final review: gate completed successfully including the microcontroller static build; the example remains 31 lines and all 21 functions are documented. Verification is complete.
