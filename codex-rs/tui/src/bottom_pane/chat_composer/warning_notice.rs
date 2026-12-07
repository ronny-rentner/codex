//! Fit warning counts and the configured warnings shortcut into the existing passive hint row.
//! Interactive hints retain priority. Warnings occupy the trailing edge of the hints row.
//! Only the count and warning label receive an amber accent; surrounding hints stay muted.

use super::*;
use crate::line_truncation::truncate_line_with_ellipsis_if_overflow;

impl ChatComposer {
    pub(crate) fn warning_notice_area(&self) -> Option<Rect> {
        self.footer.warning_notice_area.get()
    }

    pub(super) fn show_warning_notice(&self, options: ComposerRenderOptions<'_>) -> bool {
        options.warning_count > 0 && self.show_passive_notice(options)
    }

    pub(super) fn warning_notice_layout(
        &self,
        hint_area: Rect,
        options: ComposerRenderOptions<'_>,
    ) -> Option<(Rect, Line<'static>)> {
        if !self.show_warning_notice(options) {
            return None;
        }
        super::passive_hints::notice_layout(hint_area, options, |budget| {
            (budget >= Line::from(format!("⚠ {}", options.warning_count)).width() as u16)
                .then(|| self.warning_notice(options.warning_count, budget))
        })
    }

    pub(super) fn warning_notice(&self, count: usize, width: u16) -> Line<'static> {
        let [full, compact, count] = self.warning_labels(count);
        if full.width() <= usize::from(width) {
            return full;
        }
        if compact.width() <= usize::from(width) {
            return compact;
        }
        truncate_line_with_ellipsis_if_overflow(count, usize::from(width))
    }

    pub(super) fn warning_labels(&self, count: usize) -> [Line<'static>; 3] {
        let plural = if count == 1 { "" } else { "s" };
        let accent = crate::style::warning_notice_style();
        let secondary = crate::style::secondary_text_style();
        let shortcut = self
            .footer
            .show_warnings_key
            .map(ShortcutHint::display_label)
            .unwrap_or_else(|| "/warnings".into());
        let mut full = Line::from(vec![
            "⚠ ".into(),
            Span::styled(format!("{count} warning{plural}"), accent),
            " · ".into(),
        ])
        .style(secondary);
        full.extend(key_hint::key_label_spans(&shortcut));
        full.push_span(" to view");
        let mut compact = Line::from(vec![
            "⚠ ".into(),
            Span::styled(count.to_string(), accent),
            " · ".into(),
        ])
        .style(secondary);
        compact.extend(key_hint::key_label_spans(&shortcut));
        let count =
            Line::from(vec!["⚠ ".into(), Span::styled(count.to_string(), accent)]).style(secondary);
        [full, compact, count]
    }
}

#[cfg(test)]
#[path = "warning_notice_tests.rs"]
mod tests;
