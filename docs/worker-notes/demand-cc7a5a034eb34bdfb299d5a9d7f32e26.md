I will add prerequisite regression tests and make the project gate require its tools and targets.
I will preserve repository-file guards and add workflow action pin validation without adding a workflow.
I will run the focused Node tests first, then tools/gate.sh, and record any environment limitations.
Added 42 regression cases; all failed against the original gate. Added centralized prerequisites, workflow pin checks, and removed optional tool/target wrappers; checking focused tests now.
