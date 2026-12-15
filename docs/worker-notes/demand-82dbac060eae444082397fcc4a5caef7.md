I will update the crates.io release workflow to use the organization token at the publish step.
I will first change the release-workflow checks and add a negative case for misplaced tokens.
I will preserve the other release checks and limit implementation edits to the workflow and its tests.
I will run the focused Node checks and the configured offline gate, without publishing.
The new workflow checks failed against OIDC as expected; updated the release job to use the secret only on cargo publish and added relocation rejection cases.
