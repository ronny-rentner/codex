use super::*;

impl TextArea {
    pub(crate) fn has_preedit(&self) -> bool {
        !self.preedit.is_empty()
    }

    pub(crate) fn preedit(&self) -> &str {
        &self.preedit
    }

    pub(crate) fn set_preedit(&mut self, text: String) {
        if !text.is_empty() && !self.has_preedit() {
            self.mouse_selection = None;
        }
        self.preedit = text;
    }

    // Only display data is projected. Editing, undo, and copied text keep using the real buffer.
    pub(super) fn preedit_display(&self) -> Option<Self> {
        if !self.has_preedit() {
            return None;
        }
        let mut text = self.text.clone();
        text.insert_str(self.cursor_pos, &self.preedit);
        Some(Self {
            text,
            cursor_pos: self.cursor_pos + self.preedit.len(),
            elements: self
                .elements
                .iter()
                .map(|element| TextElement {
                    id: element.id,
                    range: self.preedit_display_range(&element.range),
                })
                .collect(),
            rendered_area: Cell::new(self.rendered_area.get()),
            ..Self::new()
        })
    }

    pub(super) fn preedit_display_range(&self, range: &Range<usize>) -> Range<usize> {
        let start = range.start
            + if range.start >= self.cursor_pos {
                self.preedit.len()
            } else {
                0
            };
        let end = range.end
            + if range.end > self.cursor_pos || range.start >= self.cursor_pos {
                self.preedit.len()
            } else {
                0
            };
        start..end
    }

    pub(super) fn preedit_draft_position(&self, position: usize) -> usize {
        position.min(self.cursor_pos)
            + position.saturating_sub(self.cursor_pos + self.preedit.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::MouseButton;
    use crossterm::event::MouseEvent;
    use crossterm::event::MouseEventKind;
    use pretty_assertions::assert_eq;

    #[test]
    fn multiline_preedit_is_underlined_without_changing_the_draft() {
        let mut area = TextArea::new();
        area.set_text_clearing_elements("abCD");
        area.set_cursor(2);
        area.set_preedit("é\n語".into());
        let rect = Rect::new(0, 0, 10, 3);
        let mut buffer = Buffer::empty(rect);
        let mut state = TextAreaState::default();
        StatefulWidgetRef::render_ref(&&area, rect, &mut buffer, &mut state);

        assert_eq!(area.text(), "abCD");
        assert_eq!(area.cursor(), 2);
        assert_eq!(area.desired_height(10), 2);
        assert_eq!(area.cursor_pos(rect), None);
        assert_eq!(buffer[(2, 0)].symbol(), "é");
        assert_eq!(buffer[(0, 1)].symbol(), "語");
        assert!(buffer[(2, 0)].modifier.contains(Modifier::UNDERLINED));
        assert!(!buffer[(2, 0)].modifier.contains(Modifier::DIM));
        assert_eq!(buffer[(2, 1)].symbol(), "C");
        assert!(!buffer[(2, 1)].modifier.contains(Modifier::UNDERLINED));

        area.set_preedit(String::new());
        assert_eq!(area.text(), "abCD");
        assert_eq!(area.desired_height(10), 1);
        assert_eq!(area.cursor_pos(rect), Some((2, 0)));
    }

    #[test]
    fn preview_follows_keyboard_edits_and_uses_existing_wrapping_and_scroll() {
        let mut area = TextArea::new();
        area.set_text_clearing_elements("suffix");
        area.set_cursor(0);
        area.set_preedit("first\nsecond\nthird".into());
        let display = area.preedit_display().unwrap();
        assert_eq!(area.desired_height(6), display.desired_height(6));
        let rect = Rect::new(0, 0, 6, 2);
        let mut state = TextAreaState::default();
        StatefulWidgetRef::render_ref(&&area, rect, &mut Buffer::empty(rect), &mut state);
        assert!(state.scroll > 0);

        area.input(KeyCode::Char('x').into());
        assert_eq!(area.text(), "xsuffix");
        assert_eq!(
            area.preedit_display().unwrap().text(),
            "xfirst\nsecond\nthirdsuffix"
        );
        area.input(KeyCode::Left.into());
        assert_eq!(
            area.preedit_display().unwrap().text(),
            "first\nsecond\nthirdxsuffix"
        );
    }

    #[test]
    fn starting_preedit_clears_selection_without_deleting_text_and_hit_tests_skip_preview() {
        let mut area = TextArea::new();
        area.set_text_clearing_elements("abcd");
        let rect = Rect::new(0, 0, 12, 3);
        let mut state = TextAreaState::default();
        StatefulWidgetRef::render_ref(&&area, rect, &mut Buffer::empty(rect), &mut state);
        let mouse = |kind, column, row| MouseEvent {
            kind,
            column,
            row,
            modifiers: KeyModifiers::NONE,
        };
        area.handle_mouse(mouse(MouseEventKind::Down(MouseButton::Left), 0, 0), state);
        area.handle_mouse(mouse(MouseEventKind::Drag(MouseButton::Left), 2, 0), state);
        assert_eq!(area.mouse_selection_range(), Some(0..2));
        area.set_preedit("語\nxyz".into());
        assert_eq!(area.mouse_selection_range(), None);
        assert_eq!(area.text(), "abcd");
        StatefulWidgetRef::render_ref(&&area, rect, &mut Buffer::empty(rect), &mut state);
        area.handle_mouse(mouse(MouseEventKind::Down(MouseButton::Left), 1, 1), state);
        assert_eq!(area.cursor(), 2);
        assert_eq!(area.mouse_selection_range(), None);
        area.handle_mouse(mouse(MouseEventKind::Down(MouseButton::Left), 4, 1), state);
        assert_eq!(area.cursor(), 3);
    }
}
