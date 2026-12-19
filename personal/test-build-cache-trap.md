# STOP: THIS BUILD-CACHE MISTAKE MUST NOT BE REPEATED

> [!CAUTION]
> **Do not assume that selecting fewer packages preserves or reuses the existing cache.**
>
> **`-p codex-core` changes shared dependency features and triggers recompilation even with the same profile and linker.**
>
> **Do not recommend or run another selected test build on the assumption that “one test executable” means a small build using existing dependencies. This is the repeated mistake.**
>
> **Fixed settings and experimental feature unification have not been verified to solve it.**

## Before proposing or running a build or test

- These rules cover the entire repository, including `personal/crossterm` and every nested repository, even with separate workspaces or caches. Never run Cargo builds or tests directly. If the documented recipes cannot cover a requested build or test, stop and ask before using another command.
- Use the fork’s [locked Linux build](../README-fork.md#build-and-launch) and [test recipe](../README-fork.md#run-tests). Keep the package selection, profile, linker, compiler flags and cache locations unchanged.
- To narrow a test run, append only test-name filters. Never substitute `-p` or a different test target as a performance shortcut.

## The trap

With Cargo's default feature resolution, selecting a package with `-p codex-core` can change the features enabled in shared dependencies. It does more than select which tests to run.

A dependency built with different features is a different compilation variant. That difference can also require rebuilding crates that depend on it. Keeping the same `dev-small` profile, compiler, linker, and cache directory does not prevent this.

Selecting fewer packages therefore does not guarantee less compilation or reuse of the existing application build.

## The repeated error

The assistant identified this trap, then repeatedly proposed a selected test build without establishing its effect on the existing cache. It treated “build one test executable” as a small, contained operation even though that executable's dependency requirements were the unresolved problem.

The error was not merely choosing an unfortunate flag. It was recommending another build before resolving the already-known consequence of changing package selection.

## What remains unproven

Fixed command-line settings and experimental workspace feature unification are proposed remedies, not verified solutions. Comparing planned dependency graphs does not prove that executing a build preserves or reuses the existing cached artifacts.

A fast second run of one test-build command would show reuse for that command. It would not, by itself, prove that switching between application and test builds preserves their caches.

Do not repeat the recommendation to “build one selected test executable” as though the package-selection trap has already been resolved. It has not.
