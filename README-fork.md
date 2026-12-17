# Codex CLI fork

This fork follows upstream stable releases of [OpenAI Codex](https://github.com/openai/codex) with the following changes on top.

## Changes compared with [upstream `rust-v0.178.0`](https://github.com/openai/codex/tree/rust-v0.178.0)

- Fix approval dialogs interrupting prompt entry. Approval dialogs can now stay pending until the input field is empty or you explicitly open them with **F5**.
- Fix the transcript shortcut so you can inspect the full diff while an edit awaits approval.
- Remember whether to expand [inline file diffs](docs/config-fork.md#inline-file-diffs) across sessions, independently of command output.
- Fix a bug that showed declined edits as applied in the transcript.
- Add multiline preedit support to the prompt editor. This requires a terminal that supports preedit forwarding.
- Fix a Unix input bug that left buffered text waiting for another keystroke.
- Reduce lag when scrolling through long transcripts or typing in the fullscreen prompt editor.
- Add an option to hide the fullscreen **Back to bottom** arrow.
- Add options to move usage-limit notices to the bottom line or hide them.
- Disable text shimmer and pulsing activity dots by default.
- Add an optional status line indicator showing whether Codex uses WebSocket or HTTP.
- Distinguish retry rounds from WebSocket connection attempts and failures in error messages.
- Add an option to disable the agent command center and its shortcuts.
- Fix a bug that forced Code Mode even when the user explicitly disabled it. Explicit settings for Code Mode and Code Mode Only take precedence over the model’s default.

## Build and run on Linux

The [standard installers](README.md#installing-and-running-codex-cli) install OpenAI’s release. Build this fork from source to use the changes listed above.

### Requirements for the Linux recipes in `personal/justfile`

- The [workspace Rust toolchain](codex-rs/rust-toolchain.toml) and Cargo
- `just` and a running systemd user session
- LLD on x86-64 Linux
- `cargo-nextest` for tests only

### Build and launch

> [!CAUTION]
> **Selecting fewer packages can trigger hours of recompilation.** Read the [cache warning](personal/test-build-cache-trap.md) before building or testing. The same profile and linker do not guarantee cache reuse.

Finish any merge or rebase first. Run the following commands from the repository root.

A build request authorizes regenerating outdated schemas needed for that build. Codex embeds app-server schemas in the executable, so update them **before compiling**. Run only the command for the affected schemas. Both commands select a single Cargo package and can trigger recompilation.

- Stable schemas, including internal schemas — `just write-app-server-schema`
- Experimental schemas — `just write-app-server-schema --experimental`

Build Codex with the dependency versions recorded in `Cargo.lock`.

```sh
just --justfile personal/justfile build-linux --locked
```

After a successful build, the recipe installs `codex` and `codex-code-mode-host` in `~/bin`. Both files remain available while the build cache is cleared or rebuilt. To install an existing build without recompiling, run `just --justfile personal/justfile install-linux`.

```sh
~/bin/codex
```

On first launch, [sign in with ChatGPT or configure an API key](docs/authentication.md).

## Configuration

Use `/config` for approval prompts and display preferences, `/keymap` for shortcuts and `/statusline` for connection status.
See the [fork configuration guide](docs/config-fork.md) for defaults and `config.toml` settings.

## Run tests

> [!CAUTION]
> **Use test-name filters only.** Selecting a package with `-p` can [force shared dependencies to recompile](personal/test-build-cache-trap.md) even when you only want to run one test.

Run the workspace test suite from the repository root.

```sh
just --justfile personal/justfile test-linux
```

Append one or more test-name filters to select tests. This example runs tests whose names contain `preedit_`.

```sh
just --justfile personal/justfile test-linux preedit_
```

Filters limit which tests run. Cargo can still compile the full workspace. The recipe rejects build options such as `-p` because [changing package selection can trigger recompilation](personal/test-build-cache-trap.md).

## Development

The [workspace manifest](codex-rs/Cargo.toml) pins a [Crossterm fork](https://github.com/ronny-rentner/crossterm) for preedit forwarding and buffered input on Unix. Cargo fetches it automatically.

- For release checks, merges and rebases, follow the [upstream update workflow](personal/merge-workflow.md).
- Before the first build after an upstream update, follow the [lockfile preparation steps](personal/merge-workflow.md#requested-local-build-after-an-upstream-update). Skip this step for routine rebuilds.

## License

Licensed under [Apache 2.0](LICENSE).
