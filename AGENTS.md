# Command options

Run documented commands exactly as written. When no command is specified, use the simplest command that fulfills the task. Do not add optional flags without explicit approval.

# STOP: REQUIRED READING BEFORE STARTING WORK

> [!CAUTION]
> **At the start of every session, read this file, [the fork README](README-fork.md), [the build and test cache warning](personal/test-build-cache-trap.md) and [the merge workflow](personal/merge-workflow.md) before beginning work.**

# STOP: MERGE WORKFLOW WARNING

> [!CAUTION]
> **Read [the merge workflow](personal/merge-workflow.md) before merging or rebasing. THIS MISTAKE MUST NOT BE REPEATED.**
>
> **DEFAULT: follow the latest upstream stable release, preserving our local changes. Discover the release; the user does not need to supply a version number. Follow the [complete update process](personal/merge-workflow.md#required-workflow), including Crossterm and lockfile handling.**
>
> **RELEASE CHECKS: run the [exact Git command](personal/merge-workflow.md#check-for-new-upstream-releases). Do not replace it with, or duplicate it through, GitHub API and webpage lookups.**
>
> **USE THE EXACT RELEASE TAG REPORTED TO THE USER. After identifying a new Codex release, use that same `rust-v…` tag BY NAME in the merge or rebase command. Substituting `upstream/main`, a commit hash, or another release is FORBIDDEN. Verify the tag’s commit and workspace version before starting. Read [the specific mistakes made by GPT-6 Astra](personal/merge-workflow.md#what-gpt-6-astra-did-wrong).**
>
> **A MATCHING VERSION STRING DOES NOT PROVE THE CORRECT RELEASE WAS BUILT. Verify the source ancestry. Disclose any wrong integration target immediately; never present a different source revision as the release reported to the user.**
>
> **Do not mix a merge with builds, tests, regeneration, or manual edits to generated files. Resolve source conflicts, select existing generated-file versions, finish the merge, and stop.**
>
> **NO LOCAL VERSION OVERRIDES. Preserve the selected upstream revision’s workspace version exactly, including `0.0.0`. Never manually replace it with a release number. See [the version rule](personal/merge-workflow.md#stop-no-local-version-overrides).**

# STOP: BUILD/TEST CACHE WARNING

> [!CAUTION]
> **THE BUILD AND TEST RULES APPLY EVERYWHERE IN THIS REPOSITORY, INCLUDING `personal/crossterm` AND ALL NESTED REPOSITORIES.**
>
> Use only the [documented build and test recipes](README-fork.md#build-and-run-on-linux). A separate Git repository, Cargo workspace, target directory, or cache grants no exception. Never run Cargo builds or tests directly, including inside Crossterm.
>
> For tests, use `just --justfile personal/justfile test-linux` from the repository root with test-name filters only. If the documented recipes cannot cover a requested build or test, stop and ask before using any other command.

> [!CAUTION]
> **Do not assume that selecting fewer packages preserves or reuses the existing cache. Unnecessary recompilation can cost hours.**
>
> **Read [the repeated package-selection cache trap](personal/test-build-cache-trap.md) before proposing or running Cargo builds or tests. THIS MISTAKE MUST NOT BE REPEATED.**
>
> **Selecting fewer packages changes shared dependency features. The same profile and linker do not establish cache reuse. Do not treat the proposed remedies as verified.**
