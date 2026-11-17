//! Approval preferences, warning independence, and the explicit opening shortcut.

use super::*;
use codex_config::types::ApprovalPromptMode;
use pretty_assertions::assert_eq;

#[tokio::test]
async fn saved_approval_modes_preserve_draft_and_keep_f2_separate_from_f5() -> Result<()> {
    for (mode, value) in [
        (ApprovalPromptMode::Manual, "manual"),
        (ApprovalPromptMode::WhenInputEmpty, "when_input_empty"),
    ] {
        let mut app = crate::app::test_support::make_test_app().await;
        let mut tui = crate::tui::test_support::make_test_tui()?;
        app.save_config_preference(
            &mut tui,
            crate::config_panel::ConfigPreference::ApprovalPromptMode(mode),
        )
        .await;
        let saved: toml::Value = toml::from_str(&std::fs::read_to_string(
            &app.local_settings.user_config_path,
        )?)?;
        assert_eq!(saved["tui"]["approval_prompt_mode"].as_str(), Some(value));
        assert_eq!(app.local_settings.tui.approval_prompt_mode, mode);
        assert_eq!(app.chat_widget.config_panel_tui.approval_prompt_mode, mode);
        app.chat_widget
            .apply_external_edit("unfinished draft".into());
        let mut pending_draft = Some(app.chat_widget.composer_draft_snapshot());
        app.chat_widget.apply_external_edit(String::new());
        app.chat_widget
            .push_approval_request(crate::bottom_pane::ApprovalRequest::Exec(
                crate::bottom_pane::ExecApprovalRequest {
                    kind: Default::default(),
                    thread_id: ThreadId::new(),
                    thread_label: None,
                    id: "approval".into(),
                    environment_id: None,
                    command: vec!["echo".into(), "ok".into()],
                    reason: None,
                    available_decisions: vec![
                        codex_app_server_protocol::CommandExecutionApprovalDecision::Accept,
                    ],
                    network_approval_context: None,
                    additional_permissions: None,
                },
            ));
        assert!(!app.chat_widget.has_active_modal());
        app.chat_widget
            .restore_startup_draft_when_ready(&mut pending_draft);
        assert!(pending_draft.is_none());
        assert_eq!(
            app.chat_widget.composer_text_with_pending(),
            "unfinished draft"
        );
        app.transcript_cells
            .push(Arc::new(history_cell::new_warning_event(
                "Retained warning".into(),
            )));

        let mut app_server = crate::start_embedded_app_server_for_picker(&app.config).await?;
        app.handle_tui_event(
            &mut tui,
            &mut app_server,
            TuiEvent::Key(KeyCode::F(2).into()),
        )
        .await?;
        assert!(app.chat_widget.keymap_contexts().is_warnings());
        assert!(!app.chat_widget.has_active_modal());
        app.handle_tui_event(
            &mut tui,
            &mut app_server,
            TuiEvent::Key(KeyCode::Esc.into()),
        )
        .await?;
        app.handle_tui_event(
            &mut tui,
            &mut app_server,
            TuiEvent::Key(KeyCode::F(5).into()),
        )
        .await?;
        assert!(app.chat_widget.has_active_modal());
        assert!(!app.chat_widget.keymap_contexts().is_warnings());
        for expected_modal in [false, true, false, true] {
            app.handle_tui_event(
                &mut tui,
                &mut app_server,
                TuiEvent::Key(KeyCode::F(5).into()),
            )
            .await?;
            assert_eq!(app.chat_widget.has_active_modal(), expected_modal);
        }
        assert_eq!(
            app.chat_widget.composer_text_with_pending(),
            "unfinished draft"
        );
        app_server.shutdown().await?;
    }
    Ok(())
}
