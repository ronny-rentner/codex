//! Pending approval counts and their independent shortcut in the composer's passive hint row.

use super::*;

pub(super) fn before_approval(mut area: Rect, approval: Option<Rect>) -> Rect {
    if let Some(approval) = approval {
        area.width = area
            .width
            .min(approval.x.saturating_sub(area.x).saturating_sub(/*rhs*/ 2));
    }
    area
}

impl ChatComposer {
    pub(crate) fn approval_notice_contains(&self, position: ratatui::layout::Position) -> bool {
        self.footer
            .approval_notice_area
            .get()
            .is_some_and(|area| area.contains(position))
    }

    pub(super) fn show_approval_notice(&self, options: ComposerRenderOptions<'_>) -> bool {
        options.approval_count > 0
            && !options.footer.is_some_and(|footer| footer.is_interactive)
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
        let mut compact =
            Line::from(vec![label, " · ".into()]).style(crate::style::secondary_text_style());
        compact.extend(key_hint::key_label_spans(&key));
        let mut full = compact.clone();
        full.push_span(" to review");
        let mut minimal =
            Line::from(key_hint::key_label_spans(&key)).style(crate::style::secondary_text_style());
        minimal.push_span(format!(" · {count}"));
        [full, compact, minimal]
    }

    pub(super) fn approval_notice_layout(
        &self,
        hint_area: Rect,
        options: ComposerRenderOptions<'_>,
    ) -> Option<(Rect, Line<'static>)> {
        if !self.show_approval_notice(options) || hint_area.is_empty() {
            return None;
        }
        let available = hint_area.width.saturating_sub(/*rhs*/ 1);
        let mut budget = (available / 2).max(/*other*/ 14).min(available);
        if let Some(footer) = options.footer {
            let hint_width = footer.text.width().min(usize::from(available)) as u16;
            budget = budget.min(available.saturating_sub(hint_width.saturating_add(/*rhs*/ 2)));
        }
        let line = self
            .approval_labels(options.approval_count)
            .into_iter()
            .find(|line| line.width() <= usize::from(budget))?;
        let width = line.width() as u16;
        Some((
            Rect::new(
                hint_area.right().saturating_sub(width + 1),
                hint_area.bottom() - 1,
                width,
                /*height*/ 1,
            ),
            line,
        ))
    }
}
