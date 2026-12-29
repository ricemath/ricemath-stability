I will inspect the already implemented Ada gate change and the exact retained review finding.
I will keep work within the packet's allowed paths and restore any out-of-scope changelog edit.
Then I will run the focused Rust test and available project gate checks.
The goal is to ensure absent gprbuild causes a clear failure while preserving other Ada tool behavior.
Focused test passed: the Ada gate build step fails with a PATH that has no gprbuild.
The environment does have gprbuild, so I will run the actual Ada suite and uncertain checker next.
I restored CHANGELOG.md to the declared base because the retained review finding rejects that edit.
