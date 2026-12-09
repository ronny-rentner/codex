# Configuration

For basic configuration instructions, see [this documentation](https://developers.openai.com/codex/config-basic).

For advanced configuration instructions, see [this documentation](https://developers.openai.com/codex/config-advanced).

For a full configuration reference, see [this documentation](https://developers.openai.com/codex/config-reference).

## Approval prompts

Choose **Approval prompts** under `/config` → **Input**, or set `tui.approval_prompt_mode` in `config.toml`:

- `auto` (default): open approval dialogs after typing has been idle.
- `when_input_empty`: open automatically only when the composer is empty and typing has been idle.
- `manual`: keep each approval pending until you open it.

Pending approvals show their own footer hint, including while you type. Press **F5** or click that hint to review the next request; your draft is preserved. Press **F5** again to minimize the dialog without answering, then type or queue a message. A minimized dialog stays hidden until you reopen it. **F2** continues to open warnings.
The approval shortcut can be changed through `/keymap` or `tui.keymap.global.open_approvals`.
While an approval is pending, the activity line shows **⚠ Awaiting approval**. When the dialog is closed, the line also shows the review shortcut.

```toml
[tui]
approval_prompt_mode = "manual"
```

## Composer notices

Under `/config` → **Appearance**, **Back to bottom** controls the clickable arrow above the fullscreen input. It is enabled by default.

**Usage-limit notice** offers three choices:

- **Normal** (default): the full notice above the input.
- **Off**: hide the notice.
- **Bottom line**: compact text such as “13 % of weekly left” beside the warnings.

Changes apply immediately. For example, hide the arrow and use the compact quota notice:

```toml
[tui]
show_follow_control = false
usage_notice = "bottom_line" # "normal", "off", or "bottom_line"
```

The existing return-to-latest keyboard hint and `/status` remain available.

## Lifecycle hooks

Admins can set top-level `allow_managed_hooks_only = true` in
`requirements.toml` to ignore user, project, and session hook configs while
still allowing managed hooks from requirements and managed config layers. This
setting is only supported in `requirements.toml`; putting it in `config.toml`
does not enable managed-hooks-only mode.
