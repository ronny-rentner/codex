//! Approval preferences, warning independence, and the explicit opening shortcut.

use super::*;
use codex_config::types::ApprovalPromptMode;
use pretty_assertions::assert_eq;

#[tokio::test]
async fn minimizing_approval_restores_bottom_aligned_composer() -> Result<()> {
    let mut app = crate::app::test_support::make_test_app().await;
    let size = Size::new(/*width*/ 100, /*height*/ 40);
    let mut tui = crate::tui::test_support::make_test_tui_with_size(size)?;
    tui.set_owned_screen(/*owned*/ false)?;
    app.save_config_preference(
        &mut tui,
        crate::config_panel::ConfigPreference::ApprovalPromptMode(ApprovalPromptMode::Manual),
    )
    .await;
    for index in 0..40 {
        app.insert_history_cell(
            &mut tui,
            Box::new(history_cell::PlainHistoryCell::new(vec![Line::from(
                format!("Previous message {index}"),
            )])),
        );
    }
    app.chat_widget
        .apply_external_edit("unfinished draft".into());
    app.chat_widget
        .push_approval_request(crate::bottom_pane::ApprovalRequest::Exec(
            crate::bottom_pane::ExecApprovalRequest {
                kind: Default::default(),
                thread_id: ThreadId::new(),
                thread_label: None,
                id: "approval".into(),
                environment_id: None,
                command: vec!["date".into()],
                reason: None,
                available_decisions: vec![
                    codex_app_server_protocol::CommandExecutionApprovalDecision::Accept,
                ],
                network_approval_context: None,
                additional_permissions: None,
            },
        ));
    app.render_chat_widget_frame(&mut tui, size)?;
    let composer_area = tui.terminal.viewport_area;
    assert_eq!(composer_area.bottom(), size.height);

    let mut app_server = crate::start_embedded_app_server_for_picker(&app.config).await?;
    for _ in 0..2 {
        app.handle_tui_event(
            &mut tui,
            &mut app_server,
            TuiEvent::Key(KeyCode::F(5).into()),
        )
        .await?;
        app.render_chat_widget_frame(&mut tui, size)?;
        assert!(tui.terminal.viewport_area.height > composer_area.height);
        assert!(tui.terminal.viewport_area.height < size.height);

        app.handle_tui_event(
            &mut tui,
            &mut app_server,
            TuiEvent::Key(KeyCode::F(5).into()),
        )
        .await?;
        app.handle_draw_pre_render(&mut tui, size)?;
        app.render_chat_widget_frame(&mut tui, size)?;
        assert_eq!(tui.terminal.viewport_area, composer_area);
        let screen = crate::custom_terminal::test_support::last_rendered_buffer(&tui.terminal)
            .content
            .iter()
            .map(ratatui::buffer::Cell::symbol)
            .collect::<String>();
        assert!(screen.contains("unfinished draft"), "{screen}");
        assert!(!screen.contains("Would you like"), "{screen}");
    }
    app_server.shutdown().await?;
    Ok(())
}

#[tokio::test]
async fn patch_approval_updates_retained_history_after_other_activity() -> Result<()> {
    use codex_app_server_protocol::FileUpdateChange;
    use codex_app_server_protocol::ItemStartedNotification;
    use codex_app_server_protocol::PatchApplyStatus;
    use codex_app_server_protocol::PatchChangeKind;
    use codex_app_server_protocol::ThreadItemPayload;

    for declined in [false, true] {
        let (mut app, mut events, _ops) = super::tests::make_test_app_with_channels().await;
        let mut tui = crate::tui::test_support::make_test_tui()?;
        let mut server = crate::start_embedded_app_server_for_picker(&app.config).await?;
        let thread_id = ThreadId::new();
        app.chat_widget
            .handle_thread_session(super::tests::test_thread_session(
                thread_id,
                app.config.cwd.to_path_buf(),
            ));
        app.chat_widget.handle_server_notification(
            ServerNotification::ItemStarted(ItemStartedNotification::new(
                thread_id.to_string(),
                "turn".into(),
                ThreadItemPayload::FileChange {
                    id: "edit".into(),
                    changes: vec![FileUpdateChange {
                        path: "sample.txt".into(),
                        kind: PatchChangeKind::Add,
                        diff: "new content\n".into(),
                    }],
                    status: PatchApplyStatus::InProgress,
                },
                0,
            )),
            None,
        );
        app.chat_widget.handle_apply_patch_approval_now(
            crate::approval_events::ApplyPatchApprovalRequestEvent {
                call_id: "edit".into(),
                turn_id: "turn".into(),
                changes: HashMap::from([(
                    PathBuf::from("sample.txt"),
                    crate::diff_model::FileChange::Add {
                        content: "new content\n".into(),
                    },
                )]),
                reason: None,
                grant_root: None,
            },
        );
        app.chat_widget
            .add_to_history(history_cell::new_warning_event("Later notice".into()));
        while let Ok(event) = events.try_recv() {
            Box::pin(app.handle_event(&mut tui, &mut server, event)).await?;
        }
        let history_text = |app: &App| {
            app.transcript_cells
                .iter()
                .flat_map(|cell| cell.display_lines(100))
                .map(|line| line.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        };
        let pending = history_text(&app);
        assert!(pending.contains("Awaiting approval"), "{pending}");
        assert!(pending.find("sample.txt").unwrap() < pending.find("Later notice").unwrap());
        app.chat_widget.resolve_patch_approval("edit", declined);
        app.chat_widget.dismiss_app_server_request(
            &super::app_server_requests::ResolvedAppServerRequest::FileChangeApproval {
                thread_id: thread_id.to_string(),
                id: "edit".into(),
            },
        );
        while let Ok(event) = events.try_recv() {
            Box::pin(app.handle_event(&mut tui, &mut server, event)).await?;
        }
        let resolved = history_text(&app);
        assert!(!resolved.contains("Awaiting approval"), "{resolved}");
        assert!(
            resolved.contains(if declined {
                "Edit declined"
            } else {
                "Added sample.txt"
            }),
            "{resolved}"
        );
        assert!(resolved.find("sample.txt").unwrap() < resolved.find("Later notice").unwrap());
        server.shutdown().await?;
    }
    Ok(())
}

#[tokio::test]
async fn approval_status_updates_after_parallel_activity_moves_command_into_history() -> Result<()>
{
    use codex_app_server_protocol::CommandExecutionSource;
    use codex_app_server_protocol::CommandExecutionStatus;
    use codex_app_server_protocol::ItemStartedNotification;
    use codex_app_server_protocol::ThreadItemPayload;
    use codex_app_server_protocol::WebSearchItem;

    for request_after_search in [false, true] {
        let (mut app, mut events, _ops) = super::tests::make_test_app_with_channels().await;
        let mut tui = crate::tui::test_support::make_test_tui()?;
        let mut server = crate::start_embedded_app_server_for_picker(&app.config).await?;
        let thread_id = ThreadId::new();
        app.chat_widget
            .handle_thread_session(super::tests::test_thread_session(
                thread_id,
                app.config.cwd.to_path_buf(),
            ));
        let command = ThreadItemPayload::CommandExecution {
            id: "command".into(),
            model_context: None,
            sandbox_type: None,
            command: "date".into(),
            cwd: app.config.cwd.clone().into(),
            process_id: None,
            plugin_id: None,
            script_path: None,
            source: CommandExecutionSource::Agent,
            status: CommandExecutionStatus::InProgress,
            command_actions: vec![],
            aggregated_output: None,
            exit_code: None,
            duration_ms: None,
        };
        let search = ThreadItemPayload::WebSearch(WebSearchItem {
            id: "search".into(),
            query: "parallel search".into(),
            action: None,
            results: None,
        });
        app.chat_widget.handle_server_notification(
            ServerNotification::ItemStarted(ItemStartedNotification::new(
                thread_id.to_string(),
                "turn".into(),
                command,
                0,
            )),
            None,
        );
        let search = ServerNotification::ItemStarted(ItemStartedNotification::new(
            thread_id.to_string(),
            "turn".into(),
            search,
            0,
        ));
        if request_after_search {
            app.chat_widget
                .handle_server_notification(search.clone(), None);
        }
        for id in ["first", "second"] {
            app.chat_widget.handle_exec_approval_now(
                crate::approval_events::ExecApprovalRequestEvent {
                    kind: Default::default(),
                    call_id: "command".into(),
                    approval_id: Some(id.into()),
                    turn_id: "turn".into(),
                    environment_id: None,
                    command: vec!["date".into()],
                    cwd: app.config.cwd.clone(),
                    reason: None,
                    network_approval_context: None,
                    proposed_execpolicy_amendment: None,
                    proposed_network_policy_amendments: None,
                    additional_permissions: None,
                    available_decisions: None,
                },
            );
        }
        if !request_after_search {
            app.chat_widget.handle_server_notification(search, None);
        }
        app.chat_widget
            .add_to_history(history_cell::new_warning_event("Later notice".into()));
        while let Ok(event) = events.try_recv() {
            Box::pin(app.handle_event(&mut tui, &mut server, event)).await?;
        }
        let history_text = |app: &App| {
            app.transcript_cells
                .iter()
                .flat_map(|cell| cell.display_lines(100))
                .map(|line| line.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        };
        let pending = history_text(&app);
        assert!(pending.contains("Awaiting approval"), "{pending}");
        assert!(
            pending.find("date").unwrap() < pending.find("Later notice").unwrap(),
            "{pending}"
        );

        app.chat_widget.resolve_exec_approval("first");
        while let Ok(event) = events.try_recv() {
            Box::pin(app.handle_event(&mut tui, &mut server, event)).await?;
        }
        assert!(history_text(&app).contains("Awaiting approval"));
        app.chat_widget.dismiss_app_server_request(
            &super::app_server_requests::ResolvedAppServerRequest::ExecApproval {
                thread_id: thread_id.to_string(),
                id: "second".into(),
            },
        );
        while let Ok(event) = events.try_recv() {
            Box::pin(app.handle_event(&mut tui, &mut server, event)).await?;
        }
        let resolved = history_text(&app);
        assert!(!resolved.contains("Awaiting approval"), "{resolved}");
        assert!(
            resolved.find("date").unwrap() < resolved.find("Later notice").unwrap(),
            "{resolved}"
        );
        for cell in &app.transcript_cells {
            assert!(
                !cell
                    .transcript_lines(100)
                    .iter()
                    .any(|line| line.to_string().contains("Awaiting approval"))
            );
        }
        server.shutdown().await?;
    }
    Ok(())
}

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
