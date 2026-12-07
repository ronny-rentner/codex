use super::*;
use pretty_assertions::assert_eq;

#[tokio::test]
async fn transcript_overlay_scroll_bursts_render_on_scheduled_frames() -> Result<()> {
    let mut app = make_test_app().await;
    let mut app_server = start_config_write_test_app_server(&app).await?;
    let mut tui = crate::tui::test_support::make_test_tui()?;
    app.transcript_cells = (0..100)
        .map(|index| plain_line_cell(format!("history-{index}")))
        .collect();

    for use_mouse in [false, true] {
        app.open_transcript_overlay(&mut tui);
        app.handle_tui_event(&mut tui, &mut app_server, TuiEvent::Draw)
            .await?;
        let before = tui.terminal.previous_buffer().clone();
        for _ in 0..8 {
            let event = if use_mouse {
                TuiEvent::Mouse(crossterm::event::MouseEvent {
                    kind: crossterm::event::MouseEventKind::ScrollUp,
                    column: 1,
                    row: 1,
                    modifiers: KeyModifiers::NONE,
                })
            } else {
                TuiEvent::Key(KeyCode::Up.into())
            };
            app.handle_tui_event(&mut tui, &mut app_server, event)
                .await?;
            if use_mouse {
                for kind in [MouseEventKind::ScrollLeft, MouseEventKind::ScrollRight] {
                    app.handle_tui_event(
                        &mut tui,
                        &mut app_server,
                        TuiEvent::Mouse(crossterm::event::MouseEvent {
                            kind,
                            column: 1,
                            row: 1,
                            modifiers: KeyModifiers::NONE,
                        }),
                    )
                    .await?;
                }
            }
        }
        assert_eq!(tui.terminal.previous_buffer(), &before);
        app.handle_tui_event(&mut tui, &mut app_server, TuiEvent::Draw)
            .await?;
        assert_ne!(tui.terminal.previous_buffer(), &before);
        app.close_transcript_overlay(&mut tui);
    }

    app_server.shutdown().await?;
    Ok(())
}

#[tokio::test]
async fn fullscreen_transcript_scroll_bursts_render_on_scheduled_frames() -> Result<()> {
    let mut app = make_test_app().await;
    let mut app_server = start_config_write_test_app_server(&app).await?;
    let mut tui = crate::tui::test_support::make_test_tui()?;
    tui.set_owned_screen(true)?;
    app.transcript_cells = vec![Arc::new(AgentMarkdownCell::new(
        (0..100)
            .map(|index| format!("history-{index}\n\n"))
            .collect(),
        &app.config.cwd,
    ))];

    for collapse in [false, true] {
        app.local_settings.tui.collapse_turn_details = collapse;
        for use_mouse in [false, true] {
            app.transcript_view.jump_to_latest();
            app.handle_tui_event(&mut tui, &mut app_server, TuiEvent::Draw)
                .await?;
            let before = tui.terminal.previous_buffer().clone();
            for _ in 0..8 {
                let event = if use_mouse {
                    TuiEvent::Mouse(crossterm::event::MouseEvent {
                        kind: crossterm::event::MouseEventKind::ScrollUp,
                        column: 1,
                        row: 1,
                        modifiers: KeyModifiers::NONE,
                    })
                } else {
                    TuiEvent::Key(KeyCode::PageUp.into())
                };
                app.handle_tui_event(&mut tui, &mut app_server, event)
                    .await?;
                if use_mouse {
                    for kind in [MouseEventKind::ScrollLeft, MouseEventKind::ScrollRight] {
                        app.handle_tui_event(
                            &mut tui,
                            &mut app_server,
                            TuiEvent::Mouse(crossterm::event::MouseEvent {
                                kind,
                                column: 1,
                                row: 1,
                                modifiers: KeyModifiers::NONE,
                            }),
                        )
                        .await?;
                    }
                }
            }
            assert_eq!(tui.terminal.previous_buffer(), &before);
            app.handle_tui_event(&mut tui, &mut app_server, TuiEvent::Draw)
                .await?;
            assert_ne!(tui.terminal.previous_buffer(), &before);
        }
    }

    app_server.shutdown().await?;
    tui.set_owned_screen(false)?;
    Ok(())
}
