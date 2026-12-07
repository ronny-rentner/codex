//! Approval history updates after parallel activity.

use super::*;

#[tokio::test]
async fn declined_patch_refreshes_cached_fullscreen_and_overlay_content() -> Result<()> {
    for owned in [false, true] {
        let mut app = super::test_support::make_test_app().await;
        let mut server = crate::start_embedded_app_server_for_picker(&app.config).await?;
        app.local_settings.tui.collapse_turn_details = false;
        let size = Size::new(100, 30);
        let mut tui = crate::tui::test_support::make_test_tui_with_size(size)?;
        tui.set_owned_screen(owned)?;
        app.insert_history_cell(
            &mut tui,
            Box::new(
                history_cell::new_patch_event(
                    HashMap::from([(
                        PathBuf::from("sample.txt"),
                        crate::diff_model::FileChange::Add {
                            content: "new content\n".into(),
                        },
                    )]),
                    &app.config.cwd,
                )
                .with_activity_id("edit".into()),
            ),
        );
        if !owned {
            app.open_transcript_overlay(&mut tui);
        }
        app.handle_tui_event(&mut tui, &mut server, TuiEvent::Draw).await?;
        let screen_text = |tui: &tui::Tui| {
            tui.terminal.previous_buffer().content.iter()
                .map(|cell| cell.symbol())
                .collect::<String>()
        };
        assert!(screen_text(&tui).contains("new content"));
        assert!(!screen_text(&tui).contains("Edit declined"));

        app.show_declined_file_change(&mut tui, app.chat_widget.thread_id(), "edit")?;
        app.handle_tui_event(&mut tui, &mut server, TuiEvent::Draw).await?;
        let declined = screen_text(&tui);
        assert!(declined.contains("Edit declined"), "{declined}");
        assert!(declined.contains("new content"), "{declined}");
        app.close_transcript_overlay(&mut tui);
        tui.set_owned_screen(false)?;
        server.shutdown().await?;
    }
    Ok(())
}

#[tokio::test]
async fn patch_approval_updates_retained_history_after_other_activity() -> Result<()> {
    use codex_app_server_protocol::FileUpdateChange;
    use codex_app_server_protocol::ItemCompletedNotification;
    use codex_app_server_protocol::ItemStartedNotification;
    use codex_app_server_protocol::PatchApplyStatus;
    use codex_app_server_protocol::PatchChangeKind;
    use codex_app_server_protocol::ThreadItemPayload;

    for (declined, height) in [(false, 60), (true, 60), (false, 10), (true, 10)] {
        let (mut app, mut events, _ops) = super::tests::make_test_app_with_channels().await;
        let size = Size::new(/*width*/ 100, height);
        let mut tui = crate::tui::test_support::make_test_tui_with_size(size)?;
        tui.set_owned_screen(/*owned*/ false)?;
        app.render_chat_widget_frame(&mut tui, size)?;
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
            .add_to_history(history_cell::PlainHistoryCell::new(vec![Line::from(
                "Later notice",
            )]));
        while let Ok(event) = events.try_recv() {
            Box::pin(app.handle_event(&mut tui, &mut server, event)).await?;
        }
        assert!(!app.transcript_reflow.has_pending_reflow());
        let history_text = |app: &App| {
            app.transcript_cells
                .iter()
                .flat_map(|cell| cell.display_lines(100))
                .map(|line| line.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        };
        let pending = history_text(&app);
        assert!(pending.contains("new content"), "{pending}");
        assert!(!pending.contains("Awaiting approval"), "{pending}");
        assert!(pending.find("sample.txt").unwrap() < pending.find("Later notice").unwrap());
        app.handle_draw_pre_render(&mut tui, size)?;
        app.render_chat_widget_frame(&mut tui, size)?;
        app.chat_widget.dismiss_app_server_request(
            &super::app_server_requests::ResolvedAppServerRequest::FileChangeApproval {
                thread_id: thread_id.to_string(),
                id: "edit".into(),
            },
        );
        while let Ok(event) = events.try_recv() {
            Box::pin(app.handle_event(&mut tui, &mut server, event)).await?;
        }
        assert_eq!(history_text(&app), pending);
        app.chat_widget.handle_server_notification(
            ServerNotification::ItemCompleted(ItemCompletedNotification::new(
                thread_id.to_string(),
                "turn".into(),
                ThreadItemPayload::FileChange {
                    id: "edit".into(),
                    changes: vec![],
                    status: if declined {
                        PatchApplyStatus::Declined
                    } else {
                        PatchApplyStatus::Completed
                    },
                },
                None,
                0,
            )),
            None,
        );
        while let Ok(event) = events.try_recv() {
            Box::pin(app.handle_event(&mut tui, &mut server, event)).await?;
        }
        assert!(!app.transcript_reflow.has_pending_reflow());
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
async fn resolving_approvals_preserves_command_history_after_parallel_activity() -> Result<()> {
    use codex_app_server_protocol::AgentMessageDeltaNotification;
    use codex_app_server_protocol::CommandExecutionSource;
    use codex_app_server_protocol::CommandExecutionStatus;
    use codex_app_server_protocol::ItemCompletedNotification;
    use codex_app_server_protocol::ItemStartedNotification;
    use codex_app_server_protocol::ThreadItemPayload;
    use codex_app_server_protocol::WebSearchItem;

    for request_after_search in [false, true] {
        let (mut app, mut events, _ops) = super::tests::make_test_app_with_channels().await;
        let size = Size::new(/*width*/ 100, /*height*/ 60);
        let mut tui = crate::tui::test_support::make_test_tui_with_size(size)?;
        tui.set_owned_screen(/*owned*/ false)?;
        app.render_chat_widget_frame(&mut tui, size)?;
        let mut server = crate::start_embedded_app_server_for_picker(&app.config).await?;
        let thread_id = ThreadId::new();
        app.chat_widget
            .handle_thread_session(super::tests::test_thread_session(
                thread_id,
                app.config.cwd.to_path_buf(),
            ));
        let mut command = ThreadItemPayload::CommandExecution {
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
                command.clone(),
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
            .add_to_history(history_cell::PlainHistoryCell::new(vec![Line::from(
                "Later notice",
            )]));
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
        assert!(!pending.contains("Awaiting approval"), "{pending}");
        assert!(
            pending.find("date").unwrap() < pending.find("Later notice").unwrap(),
            "{pending}"
        );
        app.handle_draw_pre_render(&mut tui, size)?;
        app.render_chat_widget_frame(&mut tui, size)?;

        for id in ["first", "second"] {
            app.chat_widget.dismiss_app_server_request(
                &super::app_server_requests::ResolvedAppServerRequest::ExecApproval {
                    thread_id: thread_id.to_string(),
                    id: id.into(),
                },
            );
            while let Ok(event) = events.try_recv() {
                Box::pin(app.handle_event(&mut tui, &mut server, event)).await?;
            }
            assert_eq!(history_text(&app), pending);
            assert!(!app.transcript_reflow.has_pending_reflow());
        }
        app.handle_draw_pre_render(&mut tui, size)?;
        app.render_chat_widget_frame(&mut tui, size)?;

        let ThreadItemPayload::CommandExecution {
            status,
            aggregated_output,
            exit_code,
            duration_ms,
            ..
        } = &mut command
        else {
            unreachable!();
        };
        *status = CommandExecutionStatus::Completed;
        *aggregated_output = Some("Mon Nov 23 17:23:09 CET 2026\n".into());
        *exit_code = Some(0);
        *duration_ms = Some(1);
        app.chat_widget.handle_server_notification(
            ServerNotification::ItemCompleted(ItemCompletedNotification::new(
                thread_id.to_string(),
                "turn".into(),
                command,
                None,
                0,
            )),
            None,
        );
        while let Ok(event) = events.try_recv() {
            Box::pin(app.handle_event(&mut tui, &mut server, event)).await?;
            assert!(!app.transcript_reflow.has_pending_reflow());
        }
        assert!(
            tui.pending_history_lines_for_test()
                .iter()
                .all(|line| !line.line.to_string().contains("Later notice")),
            "command completion must not replay earlier history"
        );
        app.handle_draw_pre_render(&mut tui, size)?;
        app.render_chat_widget_frame(&mut tui, size)?;
        let reply = "`date` completed.";
        app.chat_widget.handle_server_notification(
            ServerNotification::AgentMessageDelta(AgentMessageDeltaNotification {
                thread_id: thread_id.to_string(),
                turn_id: "turn".into(),
                item_id: "reply".into(),
                delta: reply.into(),
            }),
            None,
        );
        app.chat_widget.handle_server_notification(
            ServerNotification::ItemCompleted(ItemCompletedNotification::new(
                thread_id.to_string(),
                "turn".into(),
                ThreadItemPayload::AgentMessage {
                    moderation: None,
                    id: "reply".into(),
                    text: reply.into(),
                    phase: None,
                    memory_citation: None,
                    delivery: None,
                    questions: None,
                },
                None,
                0,
            )),
            None,
        );
        while let Ok(event) = events.try_recv() {
            Box::pin(app.handle_event(&mut tui, &mut server, event)).await?;
            assert!(!app.transcript_reflow.has_pending_reflow());
        }
        assert!(
            tui.pending_history_lines_for_test()
                .iter()
                .all(|line| !line.line.to_string().contains("Later notice")),
            "reply completion must not replay earlier history"
        );
        server.shutdown().await?;
    }
    Ok(())
}
