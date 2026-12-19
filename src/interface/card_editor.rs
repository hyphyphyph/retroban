//! The modal dialog that creates a card or edits an existing one.

use eframe::egui::{
    Align2, Color32, Context, Frame, Id, Key, KeyboardShortcut, Margin, Modal, Modifiers, Rect,
    RichText, Sense, TextEdit, Ui, pos2, vec2,
};

use crate::board::{Card, CardDraft, CardId, Column, Priority};

use super::scroller;
use super::theme::{self, CONTROL_HEIGHT};
use super::widgets::{
    self, button, button_width, default_button, dialog_frame, dialog_panel, field_marks, label,
    radio_group, rim_width, set_name, sharpen_cursor, text_field,
};

/// Saves from anywhere in the dialog, also from the description, where Enter alone
/// starts a new line.
const SAVE: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Enter);
const WIDTH: f32 = 540.0;
/// Without the frame and the title bar.
const BODY_HEIGHT: f32 = 330.0;
const MARGIN: f32 = 16.0;
const LABEL_WIDTH: f32 = 84.0;
const ROW_GAP: f32 = 12.0;
const DESCRIPTION_HEIGHT: f32 = 110.0;

pub struct CardEditor {
    /// The card being edited, or `None` for a new one.
    pub target: Option<CardId>,
    pub draft: CardDraft,
    opening: bool,
}

pub enum EditorAction {
    Save,
    Delete,
    Cancel,
}

impl CardEditor {
    pub fn new_card() -> Self {
        Self {
            target: None,
            draft: CardDraft::default(),
            opening: true,
        }
    }

    pub fn edit(card: &Card, column: Column) -> Self {
        Self {
            target: Some(card.id.clone()),
            draft: CardDraft::of(card, column),
            opening: true,
        }
    }

    /// Moves focus back into the dialog.
    pub fn refocus(&mut self) {
        self.opening = true;
    }

    /// Shows the dialog. `active` is false while another dialog stands above it.
    pub fn show(&mut self, ctx: &Context, active: bool) -> Option<EditorAction> {
        // Taken before a text field or a focused button can act on the key.
        let submitted = active && ctx.input_mut(|i| i.consume_shortcut(&SAVE));
        let modal = Modal::new(Id::unique("card editor"))
            .frame(Frame::NONE)
            .backdrop_color(Color32::TRANSPARENT)
            .show(ctx, |ui| self.contents(ui, active));
        let escaped = active && ctx.input(|i| i.key_pressed(Key::Escape));
        if escaped {
            Some(EditorAction::Cancel)
        } else if submitted && self.valid() {
            Some(EditorAction::Save)
        } else {
            modal.inner
        }
    }

    fn valid(&self) -> bool {
        self.draft.title_problem().is_none() && self.draft.due_date_problem().is_none()
    }

    fn contents(&mut self, ui: &mut Ui, active: bool) -> Option<EditorAction> {
        let look = theme::of(ui.ctx());
        let height = BODY_HEIGHT + dialog_frame(look);
        let (rect, _) = ui.allocate_exact_size(vec2(WIDTH, height), Sense::hover());
        let title = match self.target {
            None => "New card",
            Some(_) => "Edit card",
        };
        let body = dialog_panel(ui, rect, title, !active).shrink(MARGIN);
        let left = body.left() + LABEL_WIDTH;
        let field = |top: f32, width: f32, height: f32| {
            Rect::from_min_size(pos2(left, top), vec2(width, height))
        };
        let caption = |ui: &Ui, row: Rect, text: &str| {
            let at = pos2(row.left() - 10.0, row.top() + CONTROL_HEIGHT / 2.0);
            widgets::text(
                ui.painter(),
                at,
                Align2::RIGHT_CENTER,
                text,
                look.caption(),
                look.label,
            );
        };
        let beside = |row: Rect| {
            Rect::from_min_max(
                pos2(row.right() + 8.0, row.top()),
                pos2(body.right(), row.bottom()),
            )
        };

        let title_problem = self.draft.title_problem();
        let title_row = field(body.top(), 300.0, CONTROL_HEIGHT);
        caption(ui, title_row, "Title");
        let title_id = Id::unique("editor title");
        text_field(ui, title_row, title_id, &mut self.draft.title, "", "Title");
        if std::mem::take(&mut self.opening) {
            ui.memory_mut(|memory| memory.request_focus(title_id));
        }
        if let Some(problem) = title_problem {
            label(
                ui,
                beside(title_row),
                &problem.to_string(),
                look.small(),
                look.ink,
            );
        }

        let width = body.right() - left;
        let description_row = field(title_row.bottom() + ROW_GAP, width, DESCRIPTION_HEIGHT);
        caption(ui, description_row, "Description");
        self.description(ui, description_row);

        let priority_row = field(description_row.bottom() + ROW_GAP, width, CONTROL_HEIGHT);
        caption(ui, priority_row, "Priority");
        if let Some(priority) = radio_group(
            ui,
            priority_row.min,
            &Priority::ALL,
            self.draft.priority,
            Priority::label,
            |priority| format!("Priority {}", priority.label()),
        ) {
            self.draft.priority = priority;
        }

        let due_problem = self.draft.due_date_problem();
        let due_row = field(priority_row.bottom() + ROW_GAP, 104.0, CONTROL_HEIGHT);
        caption(ui, due_row, "Due date");
        text_field(
            ui,
            due_row,
            Id::unique("editor due date"),
            &mut self.draft.due_date,
            "YYYY-MM-DD",
            "Due date",
        );
        let clear = Rect::from_min_size(
            pos2(due_row.right() + 8.0, due_row.top()),
            vec2(button_width(ui, "Clear date"), CONTROL_HEIGHT),
        );
        if button(ui, clear, "Clear date", !self.draft.due_date.is_empty()).clicked() {
            self.draft.due_date.clear();
        }
        if let Some(problem) = due_problem {
            label(
                ui,
                beside(clear),
                &problem.to_string(),
                look.small(),
                look.ink,
            );
        }

        let column_row = field(due_row.bottom() + ROW_GAP, width, CONTROL_HEIGHT);
        caption(ui, column_row, "Column");
        if let Some(column) = radio_group(
            ui,
            column_row.min,
            &Column::ALL,
            self.draft.column,
            Column::name,
            |column| format!("Column {}", column.name()),
        ) {
            self.draft.column = column;
        }

        self.buttons(ui, body)
    }

    fn description(&mut self, ui: &mut Ui, rect: Rect) {
        let look = theme::of(ui.ctx());
        // A recessed edge takes its room from the margin, which keeps the text in line
        // with the other fields.
        let recess = rim_width(look) - look.line;
        let margin = Margin::from(vec2(6.0 - recess, 4.0 - recess));
        let id = Id::unique("editor description");
        let pane = scroller::pane(ui, rect, look.field, id.with("pane"), "description", |ui| {
            sharpen_cursor(ui);
            ui.add(
                TextEdit::multiline(&mut self.draft.description)
                    .id(id)
                    .text_color(look.ink)
                    .frame(Frame::NONE.inner_margin(margin))
                    .hint_text(RichText::new("Optional").color(look.faint))
                    .desired_width(f32::INFINITY)
                    // A little lower than the pane, so that it alone never scrolls.
                    .min_size(vec2(0.0, rect.height() - 2.0 * rim_width(look) - 3.0)),
            )
        });
        set_name(ui, id, "Description");
        field_marks(ui, pane.well, &pane.inner);
    }

    fn buttons(&self, ui: &mut Ui, body: Rect) -> Option<EditorAction> {
        let mut action = None;
        let size = vec2(76.0, CONTROL_HEIGHT);
        let row = Rect::from_min_max(pos2(body.left(), body.bottom() - size.y), body.max);
        let save = Rect::from_min_size(row.right_top() - vec2(size.x, 0.0), size);
        let cancel = save.translate(vec2(-size.x - 12.0, 0.0));
        if self.target.is_some() {
            let delete = Rect::from_min_size(row.min, size);
            if button(ui, delete, "Delete", true).clicked() {
                action = Some(EditorAction::Delete);
            }
        }
        if button(ui, cancel, "Cancel", true).clicked() {
            action = Some(EditorAction::Cancel);
        }
        if default_button(ui, save, "Save", self.valid()).clicked() {
            action = Some(EditorAction::Save);
        }
        action
    }
}
