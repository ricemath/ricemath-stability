Implement the C API documentation and runnable example within the six named task paths.
Read the declared plan, provenance and C boundary before describing its behavior.
Add a gate comparison for static and shared examples, verify a deliberate mismatch, then restore output.
Run the project gate and record verification and added step time for the launcher commit.
The new gate step failed before the example existed, as intended; the static example now builds and its output was captured. Drafted the API reference from the current header and error mapping; checking the README heading before inserting its section.
Static and shared example outputs match the captured document block; added gate step measured 0.46 seconds. Deliberately changed one expected number: step failed with diff; restored correct output. Simulated missing cc: exact SKIPPED message and GATE GREEN. README insertion precedes the existing Citations and licence heading, preserving it.
Full gate has passed C lint v1, including the new example, and reached Rust tests. Reviewed the six task changes against the initial checkout; existing gate steps are preserved and the example has 31 lines.
