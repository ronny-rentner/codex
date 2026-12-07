//! Approval prompt modes, minimization, and status presentation.

use super::*;

impl BottomPane {
    pub(crate) fn set_approval_prompt_mode(
        &mut self,
        mode: codex_config::types::ApprovalPromptMode,
    ) {
        self.approval_prompt_mode = mode;
        self.request_redraw();
    }

    pub(super) fn approval_can_open_automatically(&self) -> bool {
        use codex_config::types::ApprovalPromptMode;
        match self.approval_prompt_mode {
            ApprovalPromptMode::Auto => true,
            ApprovalPromptMode::WhenInputEmpty => {
                self.composer.is_empty()
                    && !self.composer.has_preedit()
                    && !self.composer.is_in_paste_burst()
                    && !self.questions.as_ref().is_some_and(|q| q.expanded)
            }
            ApprovalPromptMode::Manual => false,
        }
    }

    /// Return whether an approval is waiting for automatic or explicit opening.
    pub(crate) fn has_pending_approval(&self) -> bool {
        !self.delayed_approval_requests.is_empty() || self.minimized_approval_view.is_some()
    }

    pub(crate) fn approval_notice_contains(&self, position: ratatui::layout::Position) -> bool {
        self.no_modal_or_popup_active() && self.composer.approval_notice_contains(position)
    }

    pub(crate) fn toggle_pending_approval(&mut self) -> bool {
        if self
            .view_stack
            .last()
            .is_some_and(|view| view.approval_count() > 0)
        {
            self.minimized_approval_view = self.view_stack.pop();
            self.on_view_stack_depth_decreased();
            self.request_redraw();
            return true;
        }
        self.open_pending_approval()
    }

    pub(crate) fn open_pending_approval(&mut self) -> bool {
        if !self.view_stack.is_empty() {
            return false;
        }
        if let Some(view) = self.minimized_approval_view.take() {
            self.flush_composer_paste_burst();
            self.pause_status_timer_for_modal();
            self.push_view(view);
            return true;
        }
        let Some(first) = self.delayed_approval_requests.pop_front() else {
            return false;
        };
        self.flush_composer_paste_burst();
        let mut modal = ApprovalOverlay::new(
            first.request,
            self.app_event_tx.clone(),
            first.features,
            self.keymap.approval.clone(),
            self.keymap.list.clone(),
        );
        if self.approval_prompt_mode == codex_config::types::ApprovalPromptMode::Auto {
            // The overlay advances with pop(), so enqueue in reverse to preserve FIFO order.
            while let Some(delayed) = self.delayed_approval_requests.pop_back() {
                modal.enqueue_request(delayed.request);
            }
        }
        self.pause_status_timer_for_modal();
        self.push_view(Box::new(modal));
        true
    }

    pub(super) fn status_renderable(&self) -> Option<RenderableItem<'_>> {
        let reviewing = self
            .active_view()
            .is_some_and(|view| view.approval_count() > 0);
        if reviewing || self.has_pending_approval() {
            let mut label = String::from("⚠ Awaiting approval");
            if !reviewing
                && let Some(key) = self
                    .keymap()
                    .primary_hint(KeymapContext::Global, "open_approvals")
            {
                label.push_str(&format!(" · {} to review", key.display_label()));
            }
            return Some(RenderableItem::Owned(Box::new(Line::from(
                label.red().bold(),
            ))));
        }
        self.status_widget()
            .map(|status| RenderableItem::Owned(Box::new(status.with_timer(&self.status_timer))))
    }
}
