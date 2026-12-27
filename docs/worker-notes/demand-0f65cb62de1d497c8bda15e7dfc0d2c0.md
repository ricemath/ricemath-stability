I will check the repository rules, plan, NOTICE, dependency lockfiles, and packaging workflows.
I will implement generated third-party licence notices and wire the stated package copies and checks.
I will keep changes within the task's allowed files and avoid reading prohibited sources.
I will run focused checks and tools/gate.sh, then record the evidence.
I added the Cargo metadata notice generator and copied its result to go/NOTICE.
I corrected libm's licence label and wired generator, wheel, npm, and C archive checks.
Next I am checking Python lint, generator determinism, and the npm package test.
