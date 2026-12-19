//! The application: one board view, its dialogs, shortcuts and closing.

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::Duration;

use eframe::egui::{
    self, Color32, Context, Frame, Id, Key, KeyboardShortcut, Modal, Modifiers, Rect, Sense, Ui,
    ViewportCommand, vec2,
};

use crate::board::{BoardLogic, Project};

use super::board_view::{BoardView, FocusTarget, ProjectSwitch, ViewAction, escape_drag};
use super::card_editor::{CardEditor, EditorAction};
use super::chooser::{ChooserRequest, FileChooser, Purpose};
use super::theme::{self, CONTROL_HEIGHT};
use super::theme_mode::{ThemeChoice, ThemeFile};
use super::widgets::{button, default_button, dialog_frame, dialog_panel, paint_label, wrapped};
use super::window;

const NEW_CARD: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::N);
const FIND: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::F);
const UNDO: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Z);
const REDO: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::Z);

pub struct RetrobanApp {
    logic: BoardLogic,
    theme: ThemeChoice,
    theme_file: ThemeFile,
    view: BoardView,
    editor: Option<CardEditor>,
    /// The question that is open about losing an unsaved change.
    question: Option<Question>,
    quitting: bool,
    chooser: Box<dyn FileChooser>,
    /// What the open file chooser is for, and where its answer arrives.
    choosing: Option<(Purpose, Receiver<Option<PathBuf>>)>,
    /// The number of the failed save that the user agreed to lose by leaving.
    loss_accepted: Option<u32>,
}

enum Question {
    Quit,
    Leave(ProjectSwitch),
}

impl RetrobanApp {
    pub fn new(
        ctx: &Context,
        logic: BoardLogic,
        theme_file: ThemeFile,
        chooser: Box<dyn FileChooser>,
    ) -> Self {
        let theme = theme_file.load();
        theme::install(ctx, theme);
        Self {
            logic,
            theme,
            theme_file,
            view: BoardView::default(),
            editor: None,
            question: None,
            quitting: false,
            chooser,
            choosing: None,
            loss_accepted: None,
        }
    }

    pub fn logic(&self) -> &BoardLogic {
        &self.logic
    }

    fn handle_close(&mut self, ctx: &Context) {
        let requested = ctx.input(|i| i.viewport().close_requested());
        if requested && !self.quitting && self.logic.save_failure().is_some() {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.view.cancel_drag();
            self.question = Some(Question::Quit);
            // The question needs to be seen.
            if ctx.input(|i| i.viewport().minimized == Some(true)) {
                ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
            }
            ctx.request_repaint();
        }
    }

    /// Runs the shortcuts, unless a text field or a dialog has the keyboard.
    fn shortcuts(&mut self, ctx: &Context) {
        if escape_drag(ctx, &mut self.view) {
            return;
        }
        let busy = self.editor.is_some() || self.question.is_some() || self.view.is_dragging();
        if busy || ctx.text_edit_focused() {
            return;
        }
        let pressed = |shortcut| ctx.input_mut(|i| i.consume_shortcut(&shortcut));
        // Ctrl+Z also matches while Shift is held, so redo is looked for first.
        if pressed(REDO) {
            self.logic.redo();
        } else if pressed(UNDO) {
            self.logic.undo();
        } else if pressed(NEW_CARD) {
            self.editor = Some(CardEditor::new_card());
        } else if pressed(FIND) {
            BoardView::focus_search(ctx, &self.logic);
        }
    }

    fn perform(&mut self, ctx: &Context, frame: &eframe::Frame, action: ViewAction) {
        match action {
            ViewAction::SwitchProject(switch) => self.switch_project(ctx, frame, switch),
            ViewAction::ChooseTheme(choice) => {
                self.theme = choice;
                theme::apply(ctx, choice);
                ctx.request_repaint();
                // The choice still holds for this run when it cannot be kept.
                let _ = self.theme_file.save(choice);
            }
            ViewAction::NewCard => self.editor = Some(CardEditor::new_card()),
            ViewAction::OpenCard(id) => {
                let board = self.logic.board();
                if let (Some(card), Some((column, _))) = (board.card(&id), board.position(&id)) {
                    self.editor = Some(CardEditor::edit(card, column));
                }
            }
        }
    }

    fn show_editor(&mut self, ctx: &Context) {
        let Some(editor) = &mut self.editor else {
            return;
        };
        let Some(action) = editor.show(ctx, !self.question.is_some()) else {
            return;
        };
        let target = editor.target.clone();
        let card = match action {
            EditorAction::Cancel => target,
            EditorAction::Delete => {
                if let Some(id) = &target {
                    // The dialog is modal, so its card is still on the board.
                    let _ = self.logic.delete(id);
                }
                None
            }
            EditorAction::Save => {
                let draft = editor.draft.clone();
                let saved = match target {
                    None => self.logic.create(draft),
                    Some(id) => self.logic.edit(&id, draft).map(|()| id),
                };
                match saved {
                    Ok(id) => Some(id),
                    // The dialog names the problem and stays open.
                    Err(_) => return,
                }
            }
        };
        self.editor = None;
        self.view
            .focus(match card.filter(|id| self.logic.is_visible(id)) {
                Some(id) => FocusTarget::Card(id),
                None => FocusTarget::NewCard,
            });
        ctx.request_repaint();
    }

    /// Switches the project, asking first when that loses an unsaved change.
    fn switch_project(&mut self, ctx: &Context, frame: &eframe::Frame, switch: ProjectSwitch) {
        let failure = self.logic.save_failure().map(|failure| failure.number);
        if failure.is_some() && failure != self.loss_accepted {
            self.question = Some(Question::Leave(switch));
            ctx.request_repaint();
            return;
        }
        let switched = match switch {
            ProjectSwitch::Choose(purpose) => {
                let folder = self.logic.project().folder().to_owned();
                self.choose_file(ctx, frame, purpose, folder, "Untitled.json".to_owned());
                return;
            }
            ProjectSwitch::Open(path) => self.logic.open_project(path),
            ProjectSwitch::Create(path) => {
                let project = Project::named(&path);
                if project.path() != path && project.path().exists() {
                    // The chooser asked about the name as it was typed, not about this
                    // file, so it is to ask again before the file is replaced.
                    let name = project.path().file_name().unwrap_or_default();
                    let name = name.to_string_lossy().into_owned();
                    let folder = project.folder().to_owned();
                    self.choose_file(ctx, frame, Purpose::Create, folder, name);
                    return;
                }
                self.logic.new_project(path)
            }
        };
        self.loss_accepted = None;
        if switched {
            self.view.project_changed(ctx);
        } else {
            self.view.focus(FocusTarget::ProjectMenu);
        }
        ctx.request_repaint();
    }

    fn choose_file(
        &mut self,
        ctx: &Context,
        frame: &eframe::Frame,
        purpose: Purpose,
        folder: PathBuf,
        name: String,
    ) {
        if self.choosing.is_some() {
            return; // A chooser is open already.
        }
        let (sender, receiver) = mpsc::channel();
        self.choosing = Some((purpose, receiver));
        let request = ChooserRequest {
            purpose,
            folder,
            name,
        };
        let ctx = ctx.clone();
        let chosen = Box::new(move |file| {
            // Nobody listens any more once the window is closed.
            let _ = sender.send(file);
            ctx.request_repaint();
        });
        self.chooser.choose(request, frame, chosen);
    }

    /// Goes on once the user has chosen a file, and no dialog needs the old project.
    fn finish_choosing(&mut self, ctx: &Context, frame: &eframe::Frame) {
        if self.editor.is_some() || self.question.is_some() {
            return;
        }
        let Some((purpose, receiver)) = &self.choosing else {
            return;
        };
        let file = match receiver.try_recv() {
            Err(TryRecvError::Empty) => return,
            Ok(file) => file,
            Err(TryRecvError::Disconnected) => None,
        };
        let purpose = *purpose;
        self.choosing = None;
        match file {
            Some(path) => {
                let switch = match purpose {
                    Purpose::Open => ProjectSwitch::Open(path),
                    Purpose::Create => ProjectSwitch::Create(path),
                };
                self.switch_project(ctx, frame, switch);
            }
            None => self.loss_accepted = None,
        }
    }

    fn show_question(&mut self, ctx: &Context, frame: &eframe::Frame) {
        let Some(question) = &self.question else {
            return;
        };
        let (title, ask, confirm) = match question {
            Question::Quit => ("Quit without saving", "Quit", "Quit"),
            Question::Leave(_) => ("Leave without saving", "Leave this project", "Leave"),
        };
        let text = match self.logic.save_failure() {
            Some(failure) => format!(
                "The last change could not be saved to {}: {}. {ask} and lose the unsaved change?",
                failure.file.display(),
                failure.error
            ),
            None => format!("{ask}?"),
        };
        let modal = Modal::new(Id::unique("question"))
            .frame(Frame::NONE)
            .backdrop_color(Color32::TRANSPARENT)
            .show(ctx, |ui| question_dialog(ui, title, &text, confirm));
        let escaped = ctx.input(|i| i.key_pressed(Key::Escape));
        let answer = modal.inner.or(escaped.then_some(false));
        let Some(confirmed) = answer else {
            return;
        };
        match self.question.take() {
            Some(Question::Quit) if confirmed => {
                self.quitting = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
            Some(Question::Leave(switch)) if confirmed => {
                let failure = self.logic.save_failure();
                self.loss_accepted = failure.map(|failure| failure.number);
                self.view.focus(FocusTarget::ProjectMenu);
                self.switch_project(ctx, frame, switch);
            }
            Some(Question::Leave(_)) => self.view.focus(FocusTarget::ProjectMenu),
            _ => {
                if let Some(editor) = &mut self.editor {
                    editor.refocus();
                }
            }
        }
        ctx.request_repaint();
    }
}

impl eframe::App for RetrobanApp {
    /// Closing is decided here, because eframe leaves `ui` out while the window is
    /// hidden or minimised, and a close that is not cancelled then goes through.
    fn logic(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        self.handle_close(ctx);
    }

    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.finish_choosing(&ctx, frame);
        self.shortcuts(&ctx);
        let content = window::chrome(&ctx, self.editor.is_some() || self.question.is_some());
        if let Some(action) = self.view.show(ui, content, &mut self.logic, self.theme) {
            self.perform(&ctx, frame, action);
        }
        self.show_editor(&ctx);
        self.show_question(&ctx, frame);
        // Cards become overdue at midnight, also when nobody touches the window.
        ctx.request_repaint_after(Duration::from_secs(60));
    }

    fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
        visuals.panel_fill.to_normalized_gamma_f32()
    }
}

/// Shows the question and returns the answer once there is one.
fn question_dialog(ui: &mut Ui, title: &str, text: &str, confirm: &str) -> Option<bool> {
    const WIDTH: f32 = 420.0;
    const MARGIN: f32 = 16.0;
    let look = theme::of(ui.ctx());
    let galley = wrapped(
        ui,
        text,
        look.message(),
        look.ink,
        WIDTH - 2.0 * MARGIN - 4.0,
        8,
    );
    let height = dialog_frame(look) + galley.size().y + CONTROL_HEIGHT + 3.0 * MARGIN;
    let (rect, _) = ui.allocate_exact_size(vec2(WIDTH, height.ceil()), Sense::hover());
    let body = dialog_panel(ui, rect, title, false).shrink(MARGIN);
    paint_label(ui, body.min, galley);
    let size = vec2(76.0, CONTROL_HEIGHT);
    let yes = Rect::from_min_size(body.max - size, size);
    let cancel = yes.translate(vec2(-size.x - 12.0, 0.0));
    let mut answer = None;
    if default_button(ui, cancel, "Cancel", true).clicked() {
        answer = Some(false);
    }
    if button(ui, yes, confirm, true).clicked() {
        answer = Some(true);
    }
    answer
}
