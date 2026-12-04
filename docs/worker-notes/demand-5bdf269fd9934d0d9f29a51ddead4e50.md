I will inspect the repository rules and C API behavior, then add tests for the three listed survivors.
I will verify each changed behavior with temporary mutations and restore production code after each check.
I will document equivalent mutations and the copy_text timeout, then run the declared project gate.
The initial mutation run is active with two jobs to obey the repository CPU limit; added exported-call tests covering success, boundary errors, null detail/output and every error kind/name.
