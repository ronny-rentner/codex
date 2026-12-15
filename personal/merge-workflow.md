# STOP: DO NOT MIX MERGING WITH BUILDS OR GENERATED-FILE EDITS

> [!CAUTION]
> **THIS MISTAKE MUST NOT BE REPEATED.**
>
> **A request to merge or rebase is not permission to run builds, tests, package managers, formatters, or generators. Unresolved conflicts do not justify starting a test build.**

## The repeated mistake

GPT-6 Astra (`gpt-6-astra`) manually edited generated snapshots, then left the merge unfinished while starting a test build to regenerate snapshots and schemas. It treated regeneration and validation as prerequisites for completing the Git merge.

## Check for new upstream releases

The repeated mistake was inspecting local Git state, then querying both GitHub's API and webpage instead of querying upstream's release tags directly.

**Run this exact command from the repository root. Do not substitute or add GitHub API or webpage lookups.**

```sh
git ls-remote --tags --refs --sort=-version:refname upstream 'refs/tags/rust-v*' |
  rg -m 1 -o 'rust-v[0-9]+\.[0-9]+\.[0-9]+$'
```

This selects the newest numeric release tag, excluding prerelease names and peeled tag entries. Git reports tags, not GitHub publication status. If the command fails, report the failure; do not silently switch methods.

For a check-only request, compare with our current release, report the result, and stop. Fetching and verifying the tag's commit and workspace version belong to preparation for an authorized update.

## Required workflow

This fork follows the **latest upstream stable release**, preserving our approved local changes, unless the user explicitly requests otherwise. The user does not need to supply a version number.

1. Use the [release-check command](#check-for-new-upstream-releases). If the user only requested a release check, report the result and stop. Before an authorized update, verify its exact tag, commit, and workspace version under [the release-reference rule](#stop-use-the-release-tag-for-release-updates).
2. Before an authorized update, preserve local work, identify the previous release tag, and keep backup branches before rewriting history.
3. Use **exactly the tag reported by the release check**, by name. When asked to merge, use `git merge`; when asked to rebase, use `git rebase`. For a rebase, use the previous release tag as the cutoff and replay **only our local commits**. Never replay additional upstream-main commits.
4. Read the Crossterm revision specified by the new release's `Cargo.toml`. If that dependency base is unchanged, retain our fork revision. If it changes, rebase our local Crossterm changes onto that prescribed base. Compare the local patches, including merge resolutions, before changing Codex's dependency revision; preserve preedit support, the buffered-input fix, and their tests. Never independently merge newer Crossterm main.
5. Use Git and the source edits needed to resolve conflicts. Preserve the authorized local behavior.
6. For generated-file conflicts, select an existing committed version; use upstream's copy unless the user specifies otherwise. This includes snapshots, schemas, generated bindings, compressed exports, and lockfiles. Take `Cargo.lock` from the selected release tag. Do not hand-edit or combine generated contents, invent expected snapshot output, or regenerate files during Git integration.
7. Finish the merge or rebase and provide the Git evidence required below. If only Git integration was requested, report completion and stop.
8. Builds, tests, regeneration, and other validation require explicit user authorization. A build request includes [schema regeneration needed for that build](../README-fork.md#build-and-launch). If a build is already authorized, proceed to [post-merge build preparation](#requested-local-build-after-an-upstream-update) after Git integration is complete. Never leave a merge open while refreshing generated files.

**A claim that regeneration or testing is needed to validate the merge does not override this workflow.**

## STOP: USE THE RELEASE TAG FOR RELEASE UPDATES

> [!CAUTION]
> **THIS MISTAKE MUST NOT BE REPEATED. The Codex release tag identified and reported to the user MUST be the merge or rebase destination. Use that exact tag BY NAME. Substituting `upstream/main`, a commit hash, or another release is FORBIDDEN.**

### What GPT-6 Astra did wrong

The model **GPT-6 Astra (`gpt-6-astra`)**, identified by this session's recorded model metadata, made the following errors:

1. The user asked for new upstream releases. GPT-6 Astra identified `rust-v0.174.0`, and the user then asked to integrate that release.
2. GPT-6 Astra instead merged `upstream/main` at `8e5955ebab`, recorded by merge commit `1edb0f7f40`. The release GPT-6 Astra had reported was `rust-v0.174.0` at `2d42293d1d`.
3. GPT-6 Astra subsequently merged the correct tag on top of that wrong history, recorded by merge commit `fda4d1bdcd`. This retained **190 upstream-main commits absent from the release**. The resulting binary reported `0.174.0` while containing those extra changes. Adding the release tag afterward did not correct the source base.
4. GPT-6 Astra did not tell the user that it had integrated a different upstream revision. It presented the resulting binary as release `0.174.0`, although the release's version bump had been applied on top of the wrong main history. **The user discovered the source mismatch afterward.** The displayed version number concealed the incorrect source base instead of demonstrating that the requested release had been built.
5. GPT-6 Astra also merged newer upstream Crossterm code into our fork. Release `0.174.0` required dependency base `37ca4a27`, but GPT-6 Astra's merge used `dba8a0c3`. After restoring the actual Codex release source, GPT-6 Astra proposed ignoring a newer `CellSize` event to accommodate that dependency mismatch. The earlier fork revision `a81fdbfc` already preserved our preedit support and buffered-input fix on the required base.

**The user's instruction was clear. GPT-6 Astra selected the wrong source, made an incomplete correction, failed to disclose the mismatch, and misleadingly presented the binary as the requested release.**

Before starting a release merge:

1. Use the tag already reported by the [release check](#check-for-new-upstream-releases), unless the user specifies otherwise; do not select a different target from memory, local tags, or the version on `main`. Report its tag name and one verified upstream commit hash. That reported tag is the target of the subsequent update.
2. Read `codex-rs/Cargo.toml` from that tag and verify its workspace version matches the release.
3. Use that same reported tag name directly as the merge or rebase destination. Commit hashes are verification evidence, not substitutes for the tag in the command.
4. Preserve the version supplied by the upstream release commit. Do not recreate the missing commit with a manual local version override.

Before reporting completion, provide Git evidence that the result contains the selected release and no additional commits from upstream main outside that release. For a rebase, show that the commits above the selected tag are only our local commits. Review the diff against the tag to verify that the remaining changes belong to the authorized fork changes. A successful merge or matching version string alone is not proof: merging the correct tag after the wrong main revision retains the wrong changes.

If a different revision was integrated, disclose the actual revision and the mismatch immediately. Do not report the intended release as successfully integrated or built. A stable release designation belongs to upstream's published release; changing a version string does not transfer it to other source code. Describe our result as a fork based on the verified release, with our local changes.

## STOP: NO LOCAL VERSION OVERRIDES

> [!CAUTION]
> **THIS MISTAKE MUST NOT BE REPEATED. Preserve the selected upstream revision’s `[workspace.package].version` in `codex-rs/Cargo.toml` exactly. Never manually substitute a release number, an inferred version, or a local version.**

The repeated mistake was retaining a local release number through a merge, then proposing another local version bump to correct the stale display.

Before finishing a merge, verify that the workspace version matches the merged upstream revision. If upstream uses `0.0.0`, the local source build must use `0.0.0` too. A release announcement does not authorize changing it.

## Requested local build after an upstream update

1. Git integration must be finished first. From `codex-rs`, run `cargo update --workspace` once to record the selected release's workspace versions and our approved dependency forks.
2. Review the generated lockfile against the selected tag's copy. Accept only the required workspace-version and approved fork differences; preserve all other package records from that release. Commit the reviewed result with our fork changes. Do not require byte-identical upstream lockfiles when our source selects a different dependency fork.
3. Run the existing normal build from the repository root:

   ```sh
   just --justfile personal/justfile build-linux --locked
   ```

4. Keep package selection, `dev-small`, LLD, `background.slice`, and cache locations unchanged. Do not drop `--locked`, add experimental flags, or clear caches. Ordinary rebuilds do not include a dependency update.
5. After a successful build, verify the built binary's version as well as the source ancestry. Commit the reviewed changes as one commit per repository and leave the working trees clean. Report the release tag and build result. Local development does not require release packaging or publishing.

The upstream `0.174.0` [release workflow](https://github.com/openai/codex/blob/rust-v0.174.0/.github/workflows/rust-release.yml#L620-L622) explicitly documents workspace-version updates to `Cargo.lock`. Updating those generated records after Git integration is separate from changing the upstream workspace version.
