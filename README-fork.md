# Codex CLI fork

This fork follows upstream stable releases of [OpenAI Codex](https://github.com/openai/codex) with the following changes on top.

## Changes compared with [upstream `rust-v0.179.0`](https://github.com/openai/codex/tree/rust-v0.179.0)

### Features

- Finish your thought before reviewing an approval request. Upstream Codex can stop you mid-sentence and make you approve or decline before you can keep typing. With this fork, you decide when to review the request.
  - Press **F5** to put the request aside. You can finish writing and queue your message before you decide.
  - When you're ready, press **F5** again or click the pending approval count.
  - You can also configure the approval dialogs to only automatically open [when the prompt is empty](docs/config-fork.md#approval-prompts).
  - A more compact dialog leaves more of the proposed changes visible while you review them.
- Remember whether to expand [inline file diffs](docs/config-fork.md#inline-file-diffs) across sessions, [independently of command output](https://github.com/openai/codex/issues/49167).
- Make [double-click selection](docs/config-fork.md#double-click-selection) configurable with `tui.word_separators` so you can [match your terminal’s selection behavior](https://github.com/openai/codex/issues/66116#issuecomment-7474179058). The new defaults keep paths and URLs intact.
- Add multiline preedit support to the prompt editor for local voice typing. This requires a terminal that supports preedit forwarding.
- Add an option to hide the fullscreen **Back to bottom** arrow.
- Add options to move usage-limit notices to the bottom line or hide them.
- Disable text shimmer and pulsing activity dots by default.
- Add an optional [`transport` indicator](docs/config-fork.md#connection-status) to `/statusline`. It shows **W** for WebSocket or **H** for HTTP once the connection is established.
- Distinguish retry rounds from WebSocket connection attempts and failures in error messages.
- Add an option to [disable the agent command center and its shortcuts](https://github.com/openai/codex/issues/64319).

### Bug fixes

#### Scrolling and text input

- Fix [lag when scrolling long transcripts](https://github.com/openai/codex/issues/66116) with a TrackPoint or mouse wheel, both in fullscreen mode and in the transcript overlay.
- Fix [stuttering when a TrackPoint sends horizontal scroll events](https://github.com/openai/codex/issues/66116#issuecomment-7489217075) during vertical scrolling.
- Fix a bug that could ignore the first scroll immediately after opening the transcript overlay.
- Fix [lag when holding down **Page Up** or **Page Down**](https://github.com/openai/codex/issues/66116#issuecomment-7489217075) in the fullscreen transcript.
- Fix typing lag in the fullscreen prompt editor when a long transcript is visible.
- Fix a Unix input bug that left buffered text waiting for another keystroke.
- [Keep the cursor at the insertion point in the prompt](https://github.com/openai/codex/issues/69383) while you select transcript text.
- Fix [the shortcut shown next to `+ N lines`](https://github.com/openai/codex/issues/67840) so it expands command output in place, just like a click.
- Keep **Show details** and **Hide details** under the pointer when expanding or collapsing transcript entries.

#### Approval requests

- Prevent approval dialogs from interrupting typing or covering an unfinished answer to a question.
- Keep approval requests in the conversation pane they belong to.
- Fix the transcript shortcut so you can inspect the full diff while an edit awaits approval or expand command output behind a dialog.
- Keep queued messages visible when you open or minimize an approval dialog.
- Keep the proposed command visible while it awaits approval, even when other activity appears in the transcript.

#### Rejected edits and commands

- Fix a bug that [reported rejected edits to the model as aborted](https://github.com/openai/codex/issues/67618). Codex warned that commands might have partially executed. That led the model to run `diff` to see whether the file had changed, even though the edit never started.
  - Choosing **No** rejects just the proposed edit. Codex can continue with the rest of your request.
  - You can still inspect the proposed diff under **Edit declined**.
  - The model receives the exact message `Patch rejected by user before execution. No changes were applied.`
- Stop showing [exit status `1` for commands declined before execution](https://github.com/openai/codex/issues/69576).
  - The command never ran, so the transcript omits the misleading `Exited (status 1)` and `(no output)` lines. Any actual output remains visible.

#### Code Mode

- Fix a bug that [forced Code Mode even when the user explicitly disabled it](https://github.com/openai/codex/issues/63611). Explicit settings for Code Mode and Code Mode Only take precedence over the model’s default.
  - To have the model call tools directly, set [`features.code_mode` and `features.code_mode_only`](docs/config-fork.md#agents-and-tools) to `false`. This works even when the model defaults to Code Mode Only.
  - If neither you nor your administrator sets either option, Codex follows the model’s default.
  - If you enable Code Mode for a model that advertises only direct tool use, Codex warns you.

## Build and run on Linux

The [standard installers](README.md#installing-and-running-codex-cli) install OpenAI’s release. Build this fork from source to use the changes listed above.

The Linux build uses the `dev-small` profile with optimization level 2, debug assertions off and integer overflow checks off. Debug-only commands such as `/test-approval` and `/rollout` are unavailable.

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

To install the built `codex` and `codex-code-mode-host` in `~/bin`, run `just --justfile personal/justfile install-linux`. Both files remain available while the build cache is cleared or rebuilt.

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
