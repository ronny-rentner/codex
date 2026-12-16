//! Fit whole composer hints with navigation and actions on the left and indicators on the right.
//! Request a second row only when a compact input mode (Shell, Vim, Plan) and a
//! current action (queue or active side conversation) fit separately but not together.
//! In two rows, navigation and modes stay above actions and the remaining indicators.
//! Shorten or drop labels in collapse order. If a row still overflows, refill it
//! in interaction priority order, then paint the surviving labels in reading order.

use super::*;
use crate::bottom_pane::PASTE_REVIEW_HINT;
use crate::bottom_pane::footer::goal_status_indicator_line;
use crate::bottom_pane::footer::mode_indicator_line;
use crate::line_truncation::line_width;
use crate::style::secondary_text_style;
use ratatui::style::Styled;

// Declaration order is the reading order within each side.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Agents,
    Shortcuts,
    Action,
    Interrupt,
    Side,
    SideNav,
    AgentName,
    Shell,
    Vim,
    Plan,
    Goal,
    Ide,
    Context,
    Usage,
    Warning,
    Approval,
}

use Kind::*;

impl Kind {
    fn is_input_mode(self) -> bool {
        matches!(self, Shell | Vim | Plan)
    }

    fn left(self) -> bool {
        matches!(
            self,
            Agents | Shortcuts | Action | Interrupt | Side | SideNav
        )
    }

    fn row(self, two_rows: bool) -> usize {
        usize::from(
            two_rows && !self.is_input_mode() && !matches!(self, Agents | Shortcuts | SideNav),
        )
    }
}

fn joined_width(first: usize, second: usize) -> usize {
    first + second + usize::from(first > 0 && second > 0) * 3
}

struct Label {
    kind: Kind,
    forms: Vec<(usize, Line<'static>)>,
    selected: Option<usize>,
}

impl Label {
    fn width(&self) -> usize {
        self.selected
            .and_then(|i| self.forms.get(i))
            .map_or(0, |(cells, _)| *cells)
    }
}

#[derive(Default)]
pub(super) struct Hints {
    labels: Vec<Label>,
}

#[derive(Default, Clone, Copy)]
struct Row {
    left: usize,
    right: usize,
}

impl Row {
    fn width(self) -> usize {
        self.left + self.right + usize::from(self.left > 0 && self.right > 0)
    }
}

impl Hints {
    fn add(&mut self, kind: Kind, forms: impl IntoIterator<Item = Line<'static>>) {
        let forms: Vec<_> = forms
            .into_iter()
            .map(|line| (line_width(&line), line))
            .filter(|(cells, _)| *cells > 0)
            .collect();
        if !forms.is_empty() {
            self.labels.push(Label {
                kind,
                forms,
                selected: Some(0),
            });
        }
    }

    pub(super) fn desired_rows(&self, width: u16) -> u16 {
        let width = usize::from(width);
        let mut compact = Row::default();
        let mut any_fits = false;
        for label in &self.labels {
            let Some(&(cells, _)) = label.forms.last() else {
                continue;
            };
            any_fits |= cells <= width;
            let group = if label.kind.is_input_mode() {
                &mut compact.right
            } else if matches!(label.kind, Action | Side) {
                &mut compact.left
            } else {
                continue;
            };
            let next = joined_width(*group, cells);
            if next <= width {
                *group = next;
            }
        }
        u16::from(any_fits) + u16::from(compact.width() > width)
    }

    fn placement(&self, two_rows: bool) -> [Row; 2] {
        let mut rows = [Row::default(); 2];
        for label in &self.labels {
            let row = &mut rows[label.kind.row(two_rows)];
            let group = if label.kind.left() {
                &mut row.left
            } else {
                &mut row.right
            };
            *group = joined_width(*group, label.width());
        }
        rows
    }

    fn fit(&mut self, width: usize, two: bool) -> [Row; 2] {
        let mut p = self.placement(two);
        for (kind, form) in [
            (Shortcuts, None),
            (Plan, Some(1)),
            (Warning, Some(1)),
            (Approval, Some(1)),
            (Ide, Some(1)),
            (Action, Some(1)),
            (Warning, Some(2)),
            (Approval, Some(2)),
            (Agents, None),
        ] {
            if p[kind.row(two)].width() <= width {
                continue;
            }
            let Some(label) = self.labels.iter_mut().find(|label| label.kind == kind) else {
                continue;
            };
            if let Some(i) = form
                && label
                    .forms
                    .get(i)
                    .is_none_or(|(cells, _)| *cells >= label.width())
            {
                continue;
            }
            label.selected = form;
            p = self.placement(two);
        }
        let overflow = p.map(|row| row.width() > width);
        if !overflow.contains(&true) {
            return p;
        }
        // Refill only overflowing rows in interaction priority order.
        for label in &mut self.labels {
            if overflow[label.kind.row(two)] {
                label.selected = None;
            }
        }
        for kind in [
            Approval, Action, Side, Shell, Vim, Plan, Interrupt, Goal, Ide, Warning, Usage, Context, SideNav,
            AgentName, Agents, Shortcuts,
        ] {
            if !overflow[kind.row(two)] {
                continue;
            }
            if let Some(i) = self.labels.iter().position(|label| label.kind == kind) {
                self.labels[i].selected = Some(self.labels[i].forms.len() - 1);
                if self.placement(two)[kind.row(two)].width() > width {
                    self.labels[i].selected = None;
                }
            }
        }
        self.placement(two)
    }

    pub(super) fn render(mut self, area: Rect, buf: &mut Buffer) -> (Option<Rect>, Option<Rect>) {
        if area.is_empty() {
            return (None, None);
        }
        let two = area.height > 1;
        let rows = self.fit(usize::from(area.width), two);
        self.labels.sort_by_key(|label| label.kind);
        let mut cursors = rows.map(|row| [area.x, area.right() - row.right as u16]);
        let mut warning = None;
        let mut approval = None;
        for label in self.labels {
            let Some((cells, line)) = label.selected.map(|i| &label.forms[i]) else {
                continue;
            };
            let row = label.kind.row(two);
            let x = &mut cursors[row][usize::from(!label.kind.left())];
            let y = area.y + row as u16;
            // Keep the meter's extra right inset when it is alone on its side and space permits.
            let inset = label.kind == Context
                && rows[row].right == *cells
                && rows[row].width() < usize::from(area.width);
            let rect = Rect::new(*x - u16::from(inset), y, *cells as u16, 1);
            Widget::render(line, rect, buf);
            if label.kind == Warning {
                warning = Some(rect);
            }
            if label.kind == Approval {
                approval = Some(rect);
            }
            *x += *cells as u16;
            let end = if label.kind.left() {
                area.x + rows[row].left as u16
            } else {
                area.right()
            };
            if *x < end {
                buf.set_string(*x, y, " · ", secondary_text_style());
                *x += 3;
            }
        }
        (warning, approval)
    }
}

fn shortcut(key: key_hint::ShortcutHint, action: &'static str) -> Line<'static> {
    let mut line = Line::from(key.spans());
    line.push_span(action.set_style(crate::style::secondary_text_style()));
    line
}

pub(super) fn hint_area(area: Rect) -> Rect {
    let mut area = inset_footer_hint_area(area);
    area.width = area.width.saturating_sub(1);
    area
}

pub(super) fn before_notice(mut area: Rect, notice: Option<Rect>) -> Rect {
    if let Some(notice) = notice {
        area.width = area
            .width
            .min(notice.x.saturating_sub(area.x).saturating_sub(2));
    }
    area
}

pub(super) fn notice_layout(
    hint_area: Rect,
    options: ComposerRenderOptions<'_>,
    label: impl FnOnce(u16) -> Option<Line<'static>>,
) -> Option<(Rect, Line<'static>)> {
    if hint_area.is_empty() {
        return None;
    }
    let available = hint_area.width.saturating_sub(1);
    let mut budget = (available / 2).max(14).min(available);
    if let Some(footer) = options.footer {
        let hint_width = footer.text.width().min(usize::from(available)) as u16;
        budget = budget.min(available.saturating_sub(hint_width.saturating_add(2)));
    }
    let line = label(budget)?;
    let width = line.width() as u16;
    Some((
        Rect::new(
            hint_area.right().saturating_sub(width + 1),
            hint_area.bottom() - 1,
            width,
            1,
        ),
        line,
    ))
}

impl ChatComposer {
    pub(super) fn show_passive_notice(&self, options: ComposerRenderOptions<'_>) -> bool {
        !options.footer.is_some_and(|footer| footer.is_interactive)
            && matches!(self.popups.active, ActivePopup::None)
            && matches!(
                self.footer_mode(),
                FooterMode::ComposerEmpty | FooterMode::ComposerHasDraft
            )
            && self.footer.hint_override.is_none()
            && !self.footer.flash_visible()
            && self.history_search.is_none()
            && self.draft.textarea.vim_query().is_none()
            && !self.quit_shortcut_hint_visible()
    }

    pub(crate) fn approval_notice_contains(&self, position: ratatui::layout::Position) -> bool {
        self.footer
            .approval_notice_area
            .get()
            .is_some_and(|area| area.contains(position))
    }

    pub(super) fn show_approval_notice(&self, options: ComposerRenderOptions<'_>) -> bool {
        options.approval_count > 0 && self.show_passive_notice(options)
    }

    pub(super) fn approval_labels(&self, count: usize) -> [Line<'static>; 3] {
        let plural = if count == 1 { "" } else { "s" };
        let key = self
            .footer
            .show_approvals_key
            .map(ShortcutHint::display_label)
            .unwrap_or_else(|| "click".into());
        let label = Span::styled(
            format!("{count} approval{plural}"),
            crate::style::warning_notice_style(),
        );
        let mut compact = Line::from(vec![label, " · ".into()]).style(secondary_text_style());
        compact.extend(key_hint::key_label_spans(&key));
        let mut full = compact.clone();
        full.push_span(" to review");
        let mut minimal = Line::from(key_hint::key_label_spans(&key)).style(secondary_text_style());
        minimal.push_span(format!(" · {count}"));
        [full, compact, minimal]
    }

    pub(super) fn approval_notice_layout(
        &self,
        hint_area: Rect,
        options: ComposerRenderOptions<'_>,
    ) -> Option<(Rect, Line<'static>)> {
        if !self.show_approval_notice(options) {
            return None;
        }
        notice_layout(hint_area, options, |budget| {
            self.approval_labels(options.approval_count)
                .into_iter()
                .find(|line| line.width() <= usize::from(budget))
        })
    }

    pub(super) fn passive_hints(&self, options: ComposerRenderOptions<'_>) -> Option<Hints> {
        let mut hints = Hints::default();
        if self.image_paste_is_current() && !options.footer.is_some_and(|f| f.is_interactive) {
            let reminder = self
                .footer
                .image_submit_blocked
                .then_some(PASTE_REVIEW_HINT);
            let forms = reminder.into_iter().chain(["Paste pending."]);
            hints.add(Action, forms.map(|text| text.dim().into()));
            return Some(hints);
        }
        let mode = self.footer_mode();
        if options.footer.is_some()
            || self.custom_footer_height().is_some()
            || !matches!(
                mode,
                FooterMode::ComposerEmpty | FooterMode::ComposerHasDraft
            )
        {
            return None;
        }
        hints.add(Shell, self.shell_mode_footer_line());
        hints.add(Vim, self.vim_mode_indicator_span().map(Line::from));
        let can_navigate = self.has_focus && self.draft.input_enabled && !self.popup_active();
        let can_type = can_navigate && !self.blocks_direct_input;
        let show_cycle = can_type && !self.is_task_running;
        if let Some(plan) = self.footer.collaboration_mode_indicator {
            hints.add(
                Plan,
                [
                    mode_indicator_line(Some(plan), show_cycle),
                    mode_indicator_line(Some(plan), /*show_cycle_hint*/ false),
                ]
                .into_iter()
                .flatten(),
            );
        } else {
            hints.add(
                Goal,
                goal_status_indicator_line(self.footer.goal_status_indicator.as_ref()),
            );
        }
        if self.footer.ide_context_active {
            hints.add(
                Ide,
                [Line::from("IDE context".cyan()), Line::from("IDE".cyan())],
            );
        }
        if mode == FooterMode::ComposerHasDraft
            && can_type
            && self.is_task_running
            && !self.persistent_turn
            && let Some(key) = self.footer.queue_key
        {
            hints.add(
                Action,
                [
                    shortcut(key, " to queue message"),
                    shortcut(key, " to queue"),
                ],
            );
        }
        if let Some(label) = &self.footer.side_conversation_context_label {
            let kind = if self.side_conversation_active {
                Side
            } else {
                SideNav
            };
            let forms = std::iter::once(side_conversation_context_line(label));
            let forms = forms.chain(
                label
                    .split(" · ")
                    .find(|part| *part == crate::dot::reactions::LATEST_HINT)
                    .map(side_conversation_context_line),
            );
            hints.add(kind, forms);
        }
        if !self.footer.status_line_enabled
            && let Some(agent) = &self.footer.active_agent_label
        {
            hints.add(
                AgentName,
                [Line::from(agent.clone().set_style(secondary_text_style()))],
            );
        }
        if can_navigate && !self.is_in_paste_burst() {
            let empty = mode == FooterMode::ComposerEmpty;
            if empty && self.agents_navigation_available() {
                hints.add(
                    Agents,
                    [shortcut(
                        key_hint::plain(KeyCode::Left).into(),
                        " for agents",
                    )],
                );
            }
            let escape = KeyEvent::from(KeyCode::Esc);
            if let Some(key) = options.stream_interrupt_key
                && !(matches!(key, key_hint::ShortcutHint::Single(binding) if binding.parts().0 == KeyCode::Esc)
                    && self.is_agent_command())
            {
                let label = if key.is_press(escape) && self.should_handle_vim_insert_escape(escape)
                {
                    " twice to interrupt"
                } else {
                    " to interrupt"
                };
                hints.add(
                    if empty { Action } else { Interrupt },
                    [shortcut(key, label)],
                );
            } else if empty && let Some(key) = self.footer.toggle_shortcuts_key {
                hints.add(Shortcuts, [shortcut(key, " for shortcuts")]);
            }
        }
        let show_warning = self.show_warning_notice(options);
        let show_approval = self.show_approval_notice(options);
        let show_usage = options.usage_notice.is_some() && self.show_passive_notice(options);
        if !self.footer.status_line_enabled
            && !self.footer.context_window_hidden
            && self.footer.side_conversation_context_label.is_none()
            && !self.is_bang_shell_command()
        {
            if hints.labels.is_empty() && !show_warning && !show_approval && !show_usage {
                // A lone context meter retains its existing inset and narrow-width clipping.
                return None;
            }
            hints.add(
                Context,
                [context_window_line(
                    self.footer.context_window_percent,
                    self.footer.context_window_used_tokens,
                )],
            );
        }
        if show_usage {
            hints.add(Usage, options.usage_notice.cloned());
        }
        if show_warning {
            hints.add(Warning, self.warning_labels(options.warning_count));
        }
        if show_approval {
            hints.add(Approval, self.approval_labels(options.approval_count));
        }
        Some(hints)
    }
}
