use std::collections::VecDeque;

use eframe::egui;

use crate::{model::Recti, settings::ViewPreset, ui::gpu::ScaleMode};

const MAX_EDITS: usize = 100;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum ProfileField {
    Offset,
    Exposure,
    Gamma,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Bound {
    Min,
    Max,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum EditValue {
    Marquee(Recti),
    DisplayBound(Option<usize>, Bound, f32),
    DisplayRange {
        channel: Option<usize>,
        bounds: [f32; 2],
        auto: Option<bool>,
    },
    DisplayOptions {
        channel: Option<usize>,
        mode: ScaleMode,
        auto: bool,
    },
    Alpha(bool),
    PerChannel(bool),
    Colormap {
        mono: bool,
        name: String,
    },
    Profile(ProfileField, f32),
    HistogramBound(usize, f64),
    Preset(Box<ViewPreset>),
}

impl EditValue {
    fn same_target(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Marquee(_), Self::Marquee(_)) => true,
            (Self::DisplayBound(a, bound_a, _), Self::DisplayBound(b, bound_b, _)) => a == b && bound_a == bound_b,
            (Self::HistogramBound(a, _), Self::HistogramBound(b, _)) => a == b,
            (Self::Profile(a, _), Self::Profile(b, _)) => a == b,
            _ => false,
        }
    }
}

struct Edit {
    before: EditValue,
    after: EditValue,
}

struct PendingEdit {
    edit: Edit,
    seen: bool,
}

#[derive(Default)]
pub(super) struct EditHistory {
    undo: VecDeque<Edit>,
    redo: Vec<Edit>,
    pending: Option<PendingEdit>,
}

impl EditHistory {
    pub(super) fn record(&mut self, before: EditValue, after: EditValue) {
        if before != after {
            self.finish_edit();
            self.push(Edit { before, after });
        }
    }

    // Keep the first value of a drag or text session while the UI previews changes.
    pub(super) fn observe(&mut self, before: EditValue, after: EditValue, active: bool) {
        if let Some(pending) = self.pending.as_mut().filter(|pending| pending.edit.after.same_target(&after)) {
            pending.edit.after = after;
            pending.seen = true;
            if !active {
                self.finish_edit();
            }
        } else if before != after {
            self.finish_edit();
            if active {
                self.pending = Some(PendingEdit {
                    edit: Edit { before, after },
                    seen: true,
                });
            } else {
                self.push(Edit { before, after });
            }
        }
    }

    pub(super) fn end_frame(&mut self) {
        // A widget can disappear when the sidebar closes or its mode changes.
        if let Some(pending) = &mut self.pending {
            if pending.seen {
                pending.seen = false;
            } else {
                self.finish_edit();
            }
        }
    }

    pub(super) fn step(&mut self, redo: bool) -> Option<EditValue> {
        self.finish_edit();
        if redo {
            let edit = self.redo.pop()?;
            let value = edit.after.clone();
            self.undo.push_back(edit);
            Some(value)
        } else {
            let edit = self.undo.pop_back()?;
            let value = edit.before.clone();
            self.redo.push(edit);
            Some(value)
        }
    }

    pub(super) fn discard_histogram_edits(&mut self) {
        let is_histogram_edit = |edit: &Edit| matches!(edit.before, EditValue::HistogramBound(..));
        self.undo.retain(|edit| !is_histogram_edit(edit));
        self.redo.retain(|edit| !is_histogram_edit(edit));
        if self.pending.as_ref().is_some_and(|pending| is_histogram_edit(&pending.edit)) {
            self.pending = None;
        }
    }

    fn finish_edit(&mut self) {
        if let Some(pending) = self.pending.take().filter(|pending| pending.edit.before != pending.edit.after) {
            self.push(pending.edit);
        }
    }

    fn push(&mut self, edit: Edit) {
        if self.undo.len() == MAX_EDITS {
            self.undo.pop_front();
        }
        self.undo.push_back(edit);
        self.redo.clear();
    }
}

pub(super) fn value_edit_active(response: &egui::Response) -> bool {
    response.dragged()
        || (response.ctx.memory(|memory| memory.has_focus(response.id)) && response.ctx.text_edit_focused())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gamma(value: f32) -> EditValue {
        EditValue::Profile(ProfileField::Gamma, value)
    }

    fn exposure(value: f32) -> EditValue {
        EditValue::Profile(ProfileField::Exposure, value)
    }

    #[test]
    fn continuous_edits_share_one_step_with_independent_changes_in_order() {
        let mut history = EditHistory::default();
        history.observe(gamma(1.0), gamma(1.5), true);
        history.end_frame();
        history.observe(gamma(1.5), gamma(2.0), true);
        history.end_frame();
        history.observe(gamma(2.0), gamma(2.0), false);
        history.record(exposure(0.0), exposure(3.0));

        assert_eq!(history.step(false), Some(exposure(0.0)));
        assert_eq!(history.step(false), Some(gamma(1.0)));
        assert_eq!(history.step(false), None);
        assert_eq!(history.step(true), Some(gamma(2.0)));
        assert_eq!(history.step(true), Some(exposure(3.0)));
    }

    #[test]
    fn only_a_new_committed_change_discards_redo() {
        let mut history = EditHistory::default();
        history.record(gamma(1.0), gamma(2.0));
        assert_eq!(history.step(false), Some(gamma(1.0)));
        history.observe(gamma(1.0), gamma(1.5), true);
        history.observe(gamma(1.5), gamma(1.0), false);
        assert_eq!(history.step(true), Some(gamma(2.0)));
        assert_eq!(history.step(false), Some(gamma(1.0)));
        history.observe(exposure(0.0), exposure(1.0), true);
        history.end_frame();
        history.end_frame(); // The editing widget disappeared.
        assert_eq!(history.step(true), None);
        assert_eq!(history.step(false), Some(exposure(0.0)));
    }

    #[test]
    fn a_new_histogram_image_discards_only_histogram_edits() {
        let mut history = EditHistory::default();
        history.record(gamma(1.0), gamma(2.0));
        history.record(EditValue::HistogramBound(0, 0.0), EditValue::HistogramBound(0, 1.0));
        assert_eq!(history.step(false), Some(EditValue::HistogramBound(0, 0.0)));
        history.observe(EditValue::HistogramBound(1, 255.0), EditValue::HistogramBound(1, 200.0), true);
        history.discard_histogram_edits();
        assert_eq!(history.step(true), None);
        assert_eq!(history.step(false), Some(gamma(1.0)));
    }
}
