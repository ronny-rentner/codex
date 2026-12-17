# Codex CLI fork configuration

These settings apply to the [Codex CLI fork](../README-fork.md). For settings shared with upstream, see the [Codex configuration reference](https://developers.openai.com/codex/config-reference).

## Approval prompts

Choose **Input → Approval prompts** in `/config` or set `tui.approval_prompt_mode` in `config.toml`. This controls when the dialog opens. It does not change which actions require approval.

| Menu option | Value | When requests open |
| --- | --- | --- |
| Automatic (default) | `"auto"` | When typing is idle, even if you have an unfinished draft. |
| When input is empty | `"when_input_empty"` | When typing is idle and the prompt is empty. |
| Manual | `"manual"` | Only when you open a pending request. |

While **Awaiting approval** is visible, press **F5** or click the approval count in the footer to review a pending request.
Press **F5** again to minimize the dialog and keep typing. A minimized dialog stays closed until you reopen it, even in Automatic mode.

Remap **F5** in `/keymap` or with `tui.keymap.global.open_approvals`. **F2** opens warnings separately.

## Double-click selection

Double-click a path or URL in the fullscreen transcript or prompt to select it. Whitespace and the characters below separate words by default.
Set `word_separators` under `[tui]` in `config.toml` to replace the list, then restart Codex. Add `:` to exclude line numbers or use `""` to split only at whitespace.

```toml
[tui]
word_separators = ",;│`|\"'()[]{}<>"
```

## Inline file diffs

In the fullscreen transcript, click **Show details** or **Hide details** on a file diff. The control stays in place as the diff expands above it. The transcript shortcut (**Ctrl+T** by default, configurable in `/keymap`) also works while an edit awaits approval.

Codex saves your last choice in `tui.expand_file_diffs` in the active configuration file. New diffs start collapsed by default. Expanding a diff leaves command output unchanged.

## Appearance

In `/config` → **Appearance**, changes to **Back to bottom** and **Usage-limit notice** take effect immediately.

| Setting | `config.toml` key | Values |
| --- | --- | --- |
| Back to bottom | `tui.show_follow_control` | `true` (default) shows the arrow when you scroll up in fullscreen mode. `false` hides it without changing keyboard navigation. |
| Usage-limit notice | `tui.usage_notice` | `"normal"` (default) shows the full notice above the prompt. `"bottom_line"` shows the remaining percentage beside warnings. `"off"` hides the notice. |

You can still check usage with `/status` when notices are hidden.

Text shimmer is off by default. To enable it, set `tui.effects.shimmer = true` with `tui.animations` enabled. Activity dots also pulse when `tui.effects.progress` is enabled.

## Connection status

Open `/statusline` and select `transport` to display the model connection type. `W` means WebSocket and `H` means HTTP.

## Agents and tools

| `config.toml` key | Behavior |
| --- | --- |
| `features.command_center` | `true` by default. Set it to `false` to disable the agents overview and its shortcuts. |
| `features.code_mode` and `features.code_mode_only` | Codex follows the model’s default unless you or your administrator set either flag. `code_mode = true` enables Code Mode when available. `code_mode_only = true` requires it and takes precedence. Set both to `false` for direct tool use. |
