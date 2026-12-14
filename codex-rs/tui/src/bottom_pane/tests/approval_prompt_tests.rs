use super::*;
use pretty_assertions::assert_eq;

#[test]
fn approval_shortcut_accepts_only_marked_pastes() {
    let (tx, mut rx) = unbounded_channel();
    let mut pane = test_pane(AppEventSender::new(tx));
    pane.push_approval_request(exec_request(), &Features::default());
    pane.handle_preedit("y".into());
    pane.handle_paste("y".into());
    assert!(pane.has_active_modal());
    assert!(pane.composer_has_preedit());
    pane.handle_terminal_paste("y".into(), /*commit*/ true);
    assert!(!pane.has_active_modal());
    assert!(!pane.composer_has_preedit());
    assert!(pane.composer_text().is_empty());
    let mut decisions = Vec::new();
    while let Ok(event) = rx.try_recv() {
        if let AppEvent::SubmitThreadOp {
            op: Op::ExecApproval { decision, .. },
            ..
        } = event
        {
            decisions.push(decision);
        }
    }
    assert_eq!(decisions, vec![CommandExecutionApprovalDecision::Accept]);
}

#[test]
fn preedit_delays_automatic_approval_opening_and_survives_f5_review() {
    let (tx, _rx) = unbounded_channel();
    let mut pane = test_pane(AppEventSender::new(tx));
    pane.set_approval_prompt_mode(codex_config::types::ApprovalPromptMode::WhenInputEmpty);
    pane.handle_preedit("unfinished\nthought".into());
    pane.push_approval_request(exec_request(), &Features::default());
    pane.pre_draw_tick_at(Instant::now() + PROMPT_TYPING_IDLE_DELAY);
    assert!(!pane.has_active_modal());
    assert!(pane.preedit_input_enabled());
    assert!(pane.toggle_pending_approval());
    assert!(pane.toggle_pending_approval());
    assert!(pane.preedit_input_enabled());
    assert!(pane.composer_has_preedit());
    assert!(pane.dismiss_preedit());
    assert!(!pane.composer_has_preedit());
    assert!(pane.composer_text().is_empty());
    pane.pre_draw_tick_at(Instant::now() + PROMPT_TYPING_IDLE_DELAY);
    assert!(pane.approval_can_open_automatically());
    assert!(!pane.has_active_modal());
    assert!(pane.toggle_pending_approval());
    assert!(pane.has_active_modal());
}

#[test]
fn manual_approvals_preserve_typing_and_require_opening_each_request() {
    let (tx, mut rx) = unbounded_channel();
    let mut pane = test_pane_with_disable_paste_burst(
        AppEventSender::new(tx),
        /*disable_paste_burst*/ true,
    );
    pane.set_approval_prompt_mode(codex_config::types::ApprovalPromptMode::Manual);
    let first = exec_request();
    let mut second = first.clone();
    if let ApprovalRequest::Exec(request) = &mut second {
        request.id = "2".into();
    }
    for request in [first, second] {
        pane.push_approval_request(request, &Features::default());
    }
    pane.pre_draw_tick_at(Instant::now() + PROMPT_TYPING_IDLE_DELAY);
    for ch in "any".chars() {
        pane.handle_key_event(KeyCode::Char(ch).into());
    }
    assert_eq!(pane.composer_text(), "any");
    assert!(!pane.has_active_modal());
    while let Ok(event) = rx.try_recv() {
        assert!(!matches!(event, AppEvent::SubmitThreadOp { .. }));
    }

    assert!(pane.open_pending_approval());
    pane.handle_key_event(KeyCode::Char('y').into());
    pane.pre_draw_tick_at(Instant::now() + PROMPT_TYPING_IDLE_DELAY);
    assert!(!pane.has_active_modal());
    assert_eq!(pane.composer_text(), "any");
    assert!(pane.open_pending_approval());
    pane.handle_key_event(KeyCode::Char('y').into());
    assert!(!pane.open_pending_approval());

    let mut approved = Vec::new();
    while let Ok(event) = rx.try_recv() {
        if let AppEvent::SubmitThreadOp {
            op: Op::ExecApproval { id, decision, .. },
            ..
        } = event
        {
            assert_eq!(decision, CommandExecutionApprovalDecision::Accept);
            approved.push(id);
        }
    }
    assert_eq!(approved, vec!["1", "2"]);
}

#[test]
fn queued_input_and_status_stay_visible_when_approvals_open_and_minimize() {
    use codex_config::types::ApprovalPromptMode;
    for mode in [
        ApprovalPromptMode::WhenInputEmpty,
        ApprovalPromptMode::Manual,
    ] {
        for width in [48, 100] {
            let (tx, _rx) = unbounded_channel();
            let mut pane = test_pane_with_disable_paste_burst(AppEventSender::new(tx), true);
            pane.set_approval_prompt_mode(mode);
            pane.set_task_running(true);
            pane.handle_paste("My queued thought".into());
            pane.push_approval_request(exec_request(), &Features::default());
            assert!(!pane.has_active_modal());
            assert!(matches!(
                pane.handle_key_event(KeyCode::Tab.into()),
                InputResult::Queued { text, .. } if text == "My queued thought"
            ));
            pane.set_pending_input_preview(vec!["My queued thought".into()], vec![], vec![]);
            pane.pre_draw_tick_at(Instant::now() + PROMPT_TYPING_IDLE_DELAY);
            if mode == ApprovalPromptMode::Manual {
                assert!(pane.toggle_pending_approval());
            }
            for _ in 0..2 {
                assert!(pane.has_active_modal());
                let height = pane.desired_height(width);
                let text = render_snapshot(&pane, Rect::new(0, 0, width, height));
                let queued = text
                    .find("My queued thought")
                    .expect("queued message remains visible");
                let approval = text
                    .find("Would you like")
                    .expect("approval remains visible");
                let status = text
                    .find("⚠ Awaiting approval")
                    .expect("approval status remains visible");
                assert!(status < queued, "{text}");
                assert!(queued < approval, "{text}");
                assert!(!text.contains("Working"), "{text}");
                assert!(!text.contains("to review"), "{text}");
                assert!(text.contains("Yes, proceed"), "{text}");
                assert!(!text.contains("edit last queued message"), "{text}");
                assert!(pane.toggle_pending_approval());
                let text =
                    render_snapshot(&pane, Rect::new(0, 0, width, pane.desired_height(width)));
                assert!(
                    text.contains("⚠ Awaiting approval · f5 to review"),
                    "{text}"
                );
                assert!(!text.contains("Working"), "{text}");
                assert!(text.contains("My queued thought"), "{text}");
                assert!(!text.contains("Would you like"), "{text}");
                assert!(pane.toggle_pending_approval());
            }
            pane.handle_key_event(KeyCode::Char('y').into());
            let text =
                render_snapshot(&pane, Rect::new(0, 0, width, pane.desired_height(width)));
            assert!(text.contains("Working"), "{text}");
            assert!(!text.contains("Awaiting approval"), "{text}");
        }
    }
}

#[test]
fn minimized_approvals_preserve_selection_and_allow_queueing_in_every_mode() {
    use codex_config::types::ApprovalPromptMode;
    for mode in [
        ApprovalPromptMode::Auto,
        ApprovalPromptMode::WhenInputEmpty,
        ApprovalPromptMode::Manual,
    ] {
        let (tx, mut rx) = unbounded_channel();
        let mut pane = test_pane_with_disable_paste_burst(AppEventSender::new(tx), true);
        pane.set_approval_prompt_mode(mode);
        pane.set_task_running(true);
        let request = exec_request();
        let ApprovalRequest::Exec(exec) = &request else {
            unreachable!()
        };
        let resolved = ResolvedAppServerRequest::ExecApproval {
            thread_id: exec.thread_id.to_string(),
            id: exec.id.clone(),
        };
        pane.push_approval_request(request, &Features::default());
        if !pane.has_active_modal() {
            assert!(pane.toggle_pending_approval());
        }
        pane.handle_key_event(KeyCode::Down.into());
        let area = Rect::new(0, 0, 100, 20);
        let mut before = Buffer::empty(area);
        pane.view_stack.last().unwrap().render(area, &mut before);

        for _ in 0..3 {
            assert!(pane.toggle_pending_approval());
            assert!(!pane.has_active_modal());
            assert!(pane.has_pending_approval());
            assert!(pane.terminal_title_requires_action());
            pane.handle_paste("queued message".into());
            assert!(
                matches!(pane.handle_key_event(KeyCode::Tab.into()), InputResult::Queued { text, .. } if text == "queued message")
            );
            pane.pre_draw_tick_at(Instant::now() + PROMPT_TYPING_IDLE_DELAY);
            assert!(!pane.has_active_modal());
            assert!(pane.toggle_pending_approval());
            let mut after = Buffer::empty(area);
            pane.view_stack.last().unwrap().render(area, &mut after);
            assert_eq!(before, after);
        }
        while let Ok(event) = rx.try_recv() {
            assert!(!matches!(event, AppEvent::SubmitThreadOp { .. }));
        }

        assert!(pane.toggle_pending_approval());
        let mut second = exec_request();
        if let ApprovalRequest::Exec(request) = &mut second {
            request.id = "2".into();
        }
        pane.push_approval_request(second, &Features::default());
        pane.pre_draw_tick_at(Instant::now() + PROMPT_TYPING_IDLE_DELAY);
        assert!(!pane.has_active_modal());
        let mut minimized = Buffer::empty(area);
        pane.as_renderable_with_options(ComposerRenderOptions::default())
            .render(area, &mut minimized);
        let rendered = snapshot_buffer(&minimized);
        assert!(
            rendered.contains("2 approvals · f5 to review"),
            "{mode:?}: {rendered}"
        );
        assert!(pane.dismiss_app_server_request(&resolved));
        assert!(pane.has_pending_approval());
        assert!(pane.toggle_pending_approval());
        pane.handle_key_event(KeyCode::Char('y').into());
        assert!(!pane.has_pending_approval());
        assert!(!pane.toggle_pending_approval());
    }
}

#[test]
fn approval_waits_until_draft_is_empty_even_after_typing_stops() {
    let (tx, _rx) = unbounded_channel();
    let mut pane = test_pane_with_disable_paste_burst(
        AppEventSender::new(tx),
        /*disable_paste_burst*/ true,
    );
    pane.set_approval_prompt_mode(codex_config::types::ApprovalPromptMode::WhenInputEmpty);
    pane.handle_paste("draft".into());
    pane.push_approval_request(exec_request(), &Features::default());
    pane.pre_draw_tick_at(Instant::now() + PROMPT_TYPING_IDLE_DELAY);
    assert!(!pane.has_active_modal());
    assert_eq!(pane.composer_text(), "draft");

    for _ in 0..5 {
        pane.handle_key_event(KeyCode::Backspace.into());
    }
    assert!(pane.composer_is_empty());
    let idle_at = pane
        .last_composer_activity_at
        .expect("deletion records activity")
        + PROMPT_TYPING_IDLE_DELAY;
    pane.pre_draw_tick_at(idle_at);
    assert!(pane.has_active_modal());
}

#[test]
fn approval_waits_while_answering_async_question() {
    let (tx, _rx) = unbounded_channel();
    let mut pane = test_pane_with_disable_paste_burst(
        AppEventSender::new(tx),
        /*disable_paste_burst*/ true,
    );
    pane.set_approval_prompt_mode(codex_config::types::ApprovalPromptMode::WhenInputEmpty);
    pane.push_async_questions(
        "message",
        &[codex_protocol::items::AsyncUserInputQuestion {
            title: "Which way?".into(),
            options: Some(vec!["Left".into(), "Right".into()]),
        }],
    );
    pane.question_editor().set_expanded(true);
    for ch in "unfinished answer".chars() {
        pane.handle_key_event(KeyCode::Char(ch).into());
    }
    pane.push_approval_request(exec_request(), &Features::default());
    pane.pre_draw_tick_at(Instant::now() + PROMPT_TYPING_IDLE_DELAY);
    assert!(!pane.has_active_modal());
    assert!(pane.has_pending_approval());
    assert!(render_snapshot(&pane, Rect::new(0, 0, 80, 20)).contains("unfinished answer"));

    assert!(pane.toggle_pending_approval());
    assert!(pane.has_active_modal());
    assert!(pane.toggle_pending_approval());
    pane.handle_key_event(KeyCode::Char('!').into());
    assert!(render_snapshot(&pane, Rect::new(0, 0, 80, 20)).contains("unfinished answer!"));
}

#[test]
fn pending_approval_modes_cover_all_approval_kinds_and_remote_dismissal() {
    let thread_id = codex_protocol::ThreadId::new();
    let requests = [
        exec_request(),
        ApprovalRequest::ApplyPatch(ApplyPatchApprovalRequest {
            thread_id,
            thread_label: None,
            id: "patch".into(),
            reason: None,
            cwd: codex_utils_absolute_path::AbsolutePathBuf::current_dir().unwrap(),
            changes: Default::default(),
        }),
        ApprovalRequest::Permissions(PermissionsApprovalRequest {
            thread_id,
            thread_label: None,
            request_id: codex_app_server_protocol::RequestId::String("permissions".into()),
            environment_id: None,
            reason: None,
            permissions: Default::default(),
        }),
        ApprovalRequest::McpElicitation(McpElicitationApprovalRequest {
            has_required_fields: false,
            thread_id,
            thread_label: None,
            server_name: "example".into(),
            environment_id: None,
            request_id: codex_app_server_protocol::RequestId::String("mcp".into()),
            message: "Allow this tool?".into(),
        }),
    ];
    for mode in [
        codex_config::types::ApprovalPromptMode::Manual,
        codex_config::types::ApprovalPromptMode::WhenInputEmpty,
    ] {
        for request in &requests {
            let (tx, _rx) = unbounded_channel();
            let mut pane = test_pane(AppEventSender::new(tx));
            pane.set_approval_prompt_mode(mode);
            pane.handle_paste("keep draft".into());
            pane.push_approval_request(request.clone(), &Features::default());
            pane.pre_draw_tick_at(Instant::now() + PROMPT_TYPING_IDLE_DELAY);
            assert!(!pane.has_active_modal());
            assert!(pane.terminal_title_requires_action());
            assert!(pane.open_pending_approval());
            assert!(pane.has_active_modal());
            assert_eq!(pane.composer_text(), "keep draft");
        }

        let (tx, _rx) = unbounded_channel();
        let mut pane = test_pane(AppEventSender::new(tx));
        pane.set_approval_prompt_mode(mode);
        pane.handle_paste("keep draft".into());
        let request = exec_request();
        let resolved = ResolvedAppServerRequest::ExecApproval {
            thread_id: request.thread_id().to_string(),
            id: "1".into(),
        };
        pane.push_approval_request(request, &Features::default());
        assert!(pane.dismiss_app_server_request(&resolved));
        assert!(!pane.open_pending_approval());
        assert!(!pane.terminal_title_requires_action());
    }
}

#[test]
fn approval_hint_and_warning_hint_keep_separate_shortcuts() {
    let (tx, _rx) = unbounded_channel();
    let mut pane = test_pane(AppEventSender::new(tx));
    pane.set_approval_prompt_mode(codex_config::types::ApprovalPromptMode::Manual);
    pane.set_task_running(true);
    pane.handle_paste("keep draft".into());
    pane.push_approval_request(exec_request(), &Features::default());
    let options = ComposerRenderOptions {
        warning_count: 2,
        separate_status_line: true,
        ..Default::default()
    };
    let area = Rect::new(0, 0, 120, 10);
    let mut buffer = Buffer::empty(area);
    pane.as_renderable_with_options(options)
        .render(area, &mut buffer);
    let text = snapshot_buffer(&buffer);
    assert!(text.contains("tab to queue message"), "{text}");
    assert!(text.contains("2 warnings · f2 to view"), "{text}");
    assert!(text.contains("1 approval · f5 to review"), "{text}");
    let warning_position = buffer
        .area
        .positions()
        .find(|position| {
            pane.warning_notice_area()
                .is_some_and(|area| area.contains(*position))
        })
        .expect("warning hit area");
    let approval_position = buffer
        .area
        .positions()
        .find(|position| pane.approval_notice_contains(*position))
        .expect("approval hit area");
    assert!(!pane.approval_notice_contains(warning_position));
    assert!(
        !pane
            .warning_notice_area()
            .is_some_and(|area| area.contains(approval_position))
    );
}
