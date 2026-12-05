# STOP: DO NOT MIX MERGING WITH BUILDS OR GENERATED-FILE EDITS

> [!CAUTION]
> **THIS MISTAKE MUST NOT BE REPEATED.**
>
> **A request to merge or rebase is not permission to run builds, tests, package managers, formatters, or generators. Unresolved conflicts do not justify starting a test build.**

## The repeated mistake

The assistant manually edited generated snapshots, then left the merge unfinished while starting a test build to regenerate snapshots and schemas. It treated regeneration and validation as prerequisites for completing the Git merge.

## Required workflow

For a release update, first verify the exact upstream release tag, its commit, and its workspace version as required by [the release-reference rule](#stop-use-the-release-tag-for-release-updates).

1. Use Git and the source edits needed to resolve conflicts. Preserve the authorized local behavior.
2. Leave generated files alone. For conflicts, select an existing committed version; use the upstream copy unless the user specifies otherwise. Do not hand-edit or combine generated contents, invent expected snapshot output, or regenerate files.
3. This includes snapshots, schemas, generated bindings, compressed exports, and lockfiles. Do not run a package manager to reconcile a lockfile during the merge.
4. Finish the merge or rebase. Report its result and stop.
5. Builds, tests, regeneration, and other validation require a separate, explicit user instruction. If generated files need refreshing, report that after finishing the merge; do not keep the merge open to refresh them.

**A claim that regeneration or testing is needed to validate the merge does not override this workflow.**

## STOP: USE THE RELEASE TAG FOR RELEASE UPDATES

> [!CAUTION]
> **THIS MISTAKE MUST NOT BE REPEATED. Merges and rebases MUST follow the user's conditions. Never substitute a different upstream reference. For release updates, the Git command MUST use the selected upstream `rust-v…` tag BY NAME as its destination. Substituting `upstream/main` or a commit hash is FORBIDDEN.**

During the `0.174.0` update, the assistant merged `upstream/main` at `8e5955ebab` instead of `rust-v0.174.0` at `2d42293d1d`. The release tag contained a separate version-bump commit absent from main’s history.

Main’s workspace version was `0.0.0`; the release commit changed it to `0.174.0`. Removing the local override and rebuilding from main therefore made the client advertise `0.0.0` to the server. The compiled workspace version feeds the API version header, User-Agent, and model-discovery request.

Before starting a release merge:

1. Identify the upstream release tag under the user's conditions. If asked to check for new releases, perform that check before selecting the tag; do not rely on memory or local tags. Verify its exact upstream commit and report only that commit hash.
2. Read `codex-rs/Cargo.toml` from that tag and verify its workspace version matches the release.
3. Use the tag name directly as the merge or rebase destination. Commit hashes are verification evidence, not substitutes for the tag in the command.
4. Preserve the version supplied by the upstream release commit. Do not recreate the missing commit with a manual local version override.

Before reporting completion, provide Git evidence that the result contains the selected release and no additional commits from upstream main outside that release. Review the diff against the tag to verify that the remaining changes belong to the authorized fork changes. A successful merge alone is not proof: merging the correct tag after the wrong main revision retains the wrong changes.

## STOP: NO LOCAL VERSION OVERRIDES

> [!CAUTION]
> **THIS MISTAKE MUST NOT BE REPEATED. Preserve the selected upstream revision’s `[workspace.package].version` in `codex-rs/Cargo.toml` exactly. Never manually substitute a release number, an inferred version, or a local version.**

The repeated mistake was retaining a local release number through a merge, then proposing another local version bump to correct the stale display.

Before finishing a merge, verify that the workspace version matches the merged upstream revision. If upstream uses `0.0.0`, the local source build must use `0.0.0` too. A release announcement does not authorize changing it.
