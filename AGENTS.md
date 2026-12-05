# STOP: MERGE WORKFLOW WARNING

> [!CAUTION]
> **Read [the merge workflow](personal/merge-workflow.md) before merging or rebasing. THIS MISTAKE MUST NOT BE REPEATED.**
>
> **MERGES AND REBASES MUST FOLLOW THE USER'S CONDITIONS. Never substitute a different upstream reference. For release updates, the Git command MUST use the selected upstream `rust-v…` tag BY NAME; substituting `upstream/main` or a commit hash as the destination is FORBIDDEN. Verify the tag’s commit and workspace version before starting. See [the release-reference rule](personal/merge-workflow.md#stop-use-the-release-tag-for-release-updates).**
>
> **Do not mix a merge with builds, tests, regeneration, or manual edits to generated files. Resolve source conflicts, select existing generated-file versions, finish the merge, and stop.**
>
> **NO LOCAL VERSION OVERRIDES. Preserve the selected upstream revision’s workspace version exactly, including `0.0.0`. Never manually replace it with a release number. See [the version rule](personal/merge-workflow.md#stop-no-local-version-overrides).**

# STOP: BUILD/TEST CACHE WARNING

> [!CAUTION]
> **Read [the repeated package-selection cache trap](personal/test-build-cache-trap.md) before proposing or running Cargo builds or tests. THIS MISTAKE MUST NOT BE REPEATED.**
>
> **Selecting fewer packages changes shared dependency features. The same profile and linker do not establish cache reuse. Do not treat the proposed remedies as verified.**

# Local application build

Run from the repository root:

```sh
just --justfile personal/justfile build-linux --locked
```

Use the existing recipe in `personal/justfile`; it selects the `dev-small` profile, LLD, and `background.slice`.
