//! The whole application, driven through its accessibility tree without a window.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use eframe::egui::{
    Color32, Event, Key, Modifiers, MouseWheelSource, MouseWheelUnit, PointerButton, Pos2,
    RawInput, Rect, ResizeDirection, Role, Shape, TouchPhase, ViewportCommand, ViewportEvent, vec2,
};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use retroban::board::{AppFiles, BoardFile, BoardLogic, CardDraft, Column, PriorityFilter};
use retroban::interface::{
    Appearance, ChooserRequest, Chosen, FileChooser, Purpose, RetrobanApp, ThemeChoice, ThemeFile,
    ThemeMode,
};
use tempfile::TempDir;

use Column::{Doing, Done, ToDo};

/// Stands in for the file chooser of the desktop.
#[derive(Clone, Default)]
struct Chooser(Rc<RefCell<Vec<(ChooserRequest, Chosen)>>>);

impl FileChooser for Chooser {
    fn choose(&self, request: ChooserRequest, _frame: &eframe::Frame, chosen: Chosen) {
        self.0.borrow_mut().push((request, chosen));
    }
}

struct App {
    directory: TempDir,
    chooser: Chooser,
    harness: Harness<'static, RetrobanApp>,
}

impl App {
    /// Starts the application on a board with the titled cards in their columns.
    fn with(cards: &[(&str, Column)]) -> Self {
        let directory = tempfile::tempdir().unwrap();
        let mut logic = BoardLogic::start(&AppFiles::in_directory(directory.path().join("data")));
        for column in Column::ALL {
            let mut titles: Vec<_> = cards.iter().filter(|card| card.1 == column).collect();
            if column == ToDo {
                titles.reverse();
            }
            for (title, _) in titles {
                logic
                    .create(CardDraft {
                        title: (*title).to_owned(),
                        column,
                        ..CardDraft::default()
                    })
                    .unwrap();
            }
        }
        Self::start(directory)
    }

    fn start(directory: TempDir) -> Self {
        let files = AppFiles::in_directory(directory.path().join("data"));
        let theme = ThemeFile::new(files.theme());
        let chooser = Chooser::default();
        let boxed = Box::new(chooser.clone());
        let harness = Harness::builder()
            .with_size(vec2(900.0, 600.0))
            .build_eframe(|cc| {
                RetrobanApp::new(&cc.egui_ctx, BoardLogic::start(&files), theme, boxed)
            });
        let mut app = Self {
            directory,
            chooser,
            harness,
        };
        app.settle();
        app
    }

    fn settle(&mut self) {
        self.harness.run_steps(5);
    }

    fn titles(&self, column: Column) -> Vec<String> {
        let board = self.harness.state().logic().board();
        let cards = board.cards(column).iter();
        cards.map(|card| card.title.clone()).collect()
    }

    fn click(&mut self, label: &str) {
        self.harness.get_by_label(label).click();
        self.settle();
    }

    fn has(&self, label: &str) -> bool {
        self.harness.query_by_label(label).is_some()
    }

    fn says(&self, part: &str) -> bool {
        self.harness.query_by_label_contains(part).is_some()
    }

    fn rect(&self, label: &str) -> Rect {
        self.harness.get_by_label(label).rect()
    }

    fn card(&self, title: &str) -> Rect {
        self.rect(&format!("{title}, Medium priority"))
    }

    fn card_focused(&self, title: &str) -> bool {
        let label = format!("{title}, Medium priority");
        self.harness.get_by_label(&label).is_focused()
    }

    /// The colour of the painted text that reads `text`.
    fn ink(&self, text: &str) -> Color32 {
        let shapes = &self.harness.output().shapes;
        let mut found = shapes.iter().filter_map(|shape| match &shape.shape {
            Shape::Text(shape) if shape.galley.text() == text => Some(&shape.galley.job),
            _ => None,
        });
        found.next().unwrap().sections[0].format.color
    }

    fn choose(&mut self, theme: ThemeMode) {
        self.click("Theme");
        self.click(&format!("{} theme", theme.name()));
    }

    fn appear(&mut self, appearance: Appearance) {
        self.click("Appearance");
        self.click(&format!("{} appearance", appearance.name()));
    }

    fn theme_file(&self) -> ThemeFile {
        ThemeFile::new(self.directory.path().join("data/theme.json"))
    }

    /// The colour of the title bar of the window.
    fn title_bar(&self) -> Color32 {
        let shapes = &self.harness.output().shapes;
        let mut found = shapes.iter().filter_map(|shape| match &shape.shape {
            // It reaches the edges of the window, which has no border of its own.
            Shape::Rect(bar) if bar.rect.width() == 900.0 && bar.rect.top() == 0.0 => {
                let height = bar.rect.height();
                (15.0..30.0).contains(&height).then_some(bar.fill)
            }
            _ => None,
        });
        found.next().unwrap()
    }

    /// The last colour that fills the middle of the named control.
    fn ground(&self, label: &str) -> Color32 {
        let middle = self.rect(label).center();
        let shapes = &self.harness.output().shapes;
        let mut found = shapes.iter().rev().filter_map(|shape| match &shape.shape {
            Shape::Rect(face) if face.rect.contains(middle) => Some(face.fill),
            _ => None,
        });
        found.find(|color| *color != Color32::TRANSPARENT).unwrap()
    }

    /// The colour that fills the place where the text that reads `text` is painted.
    fn behind(&self, text: &str) -> Color32 {
        let shapes = &self.harness.output().shapes;
        let found = shapes.iter().enumerate().find_map(|(index, shape)| {
            let Shape::Text(shape) = &shape.shape else {
                return None;
            };
            let middle = shape.pos + shape.galley.size() / 2.0;
            (shape.galley.text() == text).then_some((index, middle))
        });
        let (index, middle) = found.unwrap();
        let mut below = shapes[..index].iter().rev();
        let ground = below.find_map(|shape| match &shape.shape {
            Shape::Rect(part) if part.fill != Color32::TRANSPARENT => {
                part.rect.contains(middle).then_some(part.fill)
            }
            _ => None,
        });
        ground.unwrap()
    }

    /// Writes a project of the user's with one card in Doing.
    fn board(&self, name: &str, title: &str) -> PathBuf {
        let folder = self.directory.path().join("boards");
        let files = AppFiles::in_directory(self.directory.path().join("other"));
        fs::remove_dir_all(self.directory.path().join("other")).ok();
        let mut logic = BoardLogic::start(&files);
        let draft = CardDraft {
            title: title.to_owned(),
            column: Doing,
            ..CardDraft::default()
        };
        logic.create(draft).unwrap();
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join(format!("{name}.json"));
        fs::copy(files.default_project(), &path).unwrap();
        path
    }

    fn pick(&mut self, row: &str) {
        self.click("Project");
        let rows = self.harness.query_all_by_label_contains(row);
        rows.last().unwrap().click();
        self.settle();
    }

    /// Answers the open file chooser and returns what it was asked for.
    fn answer(&mut self, file: Option<&Path>) -> ChooserRequest {
        let (request, chosen) = self.chooser.0.borrow_mut().pop().expect("no chooser");
        chosen(file.map(Path::to_owned));
        self.settle();
        request
    }

    fn open(&mut self, file: &Path) {
        self.pick("Open…");
        assert_eq!(self.answer(Some(file)).purpose, Purpose::Open);
    }

    fn project(&self) -> String {
        self.harness.state().logic().project().name()
    }

    fn key(&mut self, modifiers: Modifiers, key: Key) {
        self.harness.key_press_modifiers(modifiers, key);
        self.settle();
    }

    fn write(&mut self, text: &str) {
        self.harness.event(Event::Text(text.to_owned()));
        self.settle();
    }

    fn pick_up(&mut self, title: &str, to: Pos2) {
        let from = self.card(title).center();
        self.harness.hover_at(from);
        self.harness.step();
        self.harness.drag_at(from);
        self.harness.step();
        self.harness.hover_at(from + (to - from) / 2.0);
        self.harness.step();
        self.harness.hover_at(to);
        self.settle();
    }

    fn drag(&mut self, title: &str, to: Pos2) {
        self.pick_up(title, to);
        self.harness.drop_at(to);
        self.settle();
    }

    fn request_close(&mut self) -> Vec<ViewportCommand> {
        let input = self.harness.input_mut();
        let viewport = input.viewports.entry(input.viewport_id).or_default();
        viewport.events.push(ViewportEvent::Close);
        self.harness.step();
        let commands = self.commands();
        let input = self.harness.input_mut();
        let viewport = input.viewports.entry(input.viewport_id).or_default();
        viewport.events.clear();
        self.settle();
        commands
    }

    fn commands(&self) -> Vec<ViewportCommand> {
        let outputs = self.harness.output().viewport_output.values();
        outputs.flat_map(|output| output.commands.clone()).collect()
    }

    /// Makes every save fail by putting a file where the directory should be.
    fn break_saving(&self) {
        let data = self.directory.path().join("data");
        fs::remove_dir_all(&data).ok();
        fs::write(&data, "").unwrap();
    }

    fn repair_saving(&self) {
        fs::remove_file(self.directory.path().join("data")).unwrap();
    }
}

const CTRL: Modifiers = Modifiers::COMMAND;
const CTRL_SHIFT: Modifiers = Modifiers::COMMAND.plus(Modifiers::SHIFT);

#[test]
fn a_card_is_created_with_the_keyboard_and_receives_focus() {
    let mut app = App::with(&[]);
    assert!(app.says("Create the first card"));
    app.key(CTRL, Key::N);
    assert!(app.harness.get_by_label("Title").is_focused());
    assert!(app.has("A title is required"));
    assert!(
        app.harness
            .get_by_label("Save")
            .accesskit_node()
            .is_disabled()
    );
    app.write("Task");
    assert!(!app.has("A title is required"));
    app.click("Save");
    assert_eq!(app.titles(ToDo), ["Task"]);
    assert!(app.card_focused("Task"));
    assert!(!app.says("Create the first card"));
    // Enter opens the focused card.
    app.key(Modifiers::NONE, Key::Enter);
    assert!(app.has("Delete"));
}

#[test]
fn an_edit_changes_all_fields_and_moves_the_card_in_one_step() {
    let mut app = App::with(&[("A", ToDo), ("B", Doing)]);
    app.click("A, Medium priority");
    app.click("Priority High");
    app.click("Column Doing");
    app.harness.get_by_label("Due date").focus();
    app.settle();
    app.write("2026-02-30");
    assert!(app.says("Not a real"));
    assert!(
        app.harness
            .get_by_label("Save")
            .accesskit_node()
            .is_disabled()
    );
    app.click("Clear date");
    app.harness.get_by_label("Due date").focus();
    app.settle();
    app.write("2000-01-02");
    app.click("Save");
    assert_eq!(app.titles(Doing), ["B", "A"]);
    assert!(app.has("A, High priority, due 2000-01-02, overdue"));
    app.click("Undo");
    assert_eq!(
        (app.titles(ToDo), app.titles(Doing)),
        (vec!["A".into()], vec!["B".into()])
    );
    assert!(
        !app.harness
            .get_by_label("Redo")
            .accesskit_node()
            .is_disabled()
    );
}

#[test]
fn escape_and_cancel_leave_the_card_and_return_focus_to_it() {
    let mut app = App::with(&[("A", ToDo)]);
    for cancel in [true, false] {
        app.click("A, Medium priority");
        app.write("changed");
        if cancel {
            app.click("Cancel");
        } else {
            app.key(Modifiers::NONE, Key::Escape);
        }
        assert!(!app.has("Save"));
        assert_eq!(app.titles(ToDo), ["A"]);
        assert!(app.card_focused("A"));
    }
}

#[test]
fn the_dialog_is_modal_and_delete_is_undoable() {
    let mut app = App::with(&[("A", ToDo), ("B", ToDo)]);
    app.click("A, Medium priority");
    app.harness.get_by_label("Undo").click();
    let corner = Pos2::new(30.0, 580.0);
    app.harness.drag_at(corner);
    app.harness.drop_at(corner);
    app.settle();
    assert!(app.has("Save"));
    app.click("Delete");
    assert_eq!(app.titles(ToDo), ["B"]);
    assert!(app.harness.get_by_label("New card").is_focused());
    app.key(CTRL, Key::Z);
    assert_eq!(app.titles(ToDo), ["A", "B"]);
    app.key(CTRL_SHIFT, Key::Z);
    assert_eq!(app.titles(ToDo), ["B"]);
}

#[test]
fn shortcuts_stay_out_of_text_fields() {
    let mut app = App::with(&[("A", ToDo)]);
    app.key(CTRL, Key::F);
    assert!(app.harness.get_by_label("Search").is_focused());
    app.write("zz");
    app.key(CTRL, Key::N);
    app.key(CTRL, Key::Z);
    assert!(!app.has("Save"));
    assert_eq!(app.titles(ToDo), ["A"]);
    // Escape leaves the field, after which the shortcuts act again.
    app.key(Modifiers::NONE, Key::Escape);
    app.key(CTRL, Key::F);
    app.write("a");
    assert_eq!(app.harness.state().logic().filter().search, "a");
}

#[test]
fn dragging_moves_a_card_to_the_gap_under_the_pointer() {
    let mut app = App::with(&[("A", ToDo), ("B", ToDo), ("X", Doing), ("Y", Doing)]);
    let gap = app.card("Y").center_top();
    app.drag("A", gap);
    assert_eq!(app.titles(Doing), ["X", "A", "Y"]);
    // Below the last card, and in a column without cards.
    let below = Pos2::new(app.card("Y").center().x, 560.0);
    app.drag("X", below);
    assert_eq!(app.titles(Doing), ["A", "Y", "X"]);
    app.drag("B", Pos2::new(800.0, 400.0));
    assert_eq!(
        (app.titles(ToDo), app.titles(Done)),
        (vec![], vec!["B".into()])
    );
    assert!(!app.has("Save"), "a drag must not open the card");
}

#[test]
fn a_drag_is_cancelled_by_escape_and_outside_the_columns() {
    let mut app = App::with(&[("A", ToDo), ("X", Doing)]);
    let target = app.card("X").center_bottom();
    app.pick_up("A", target);
    app.key(Modifiers::NONE, Key::Escape);
    app.harness.drop_at(target);
    app.settle();
    assert_eq!(app.titles(ToDo), ["A"]);
    app.drag("A", Pos2::new(450.0, 40.0));
    assert_eq!(app.titles(ToDo), ["A"]);
    assert!(!app.has("Save"));
}

#[test]
fn a_filter_without_matches_names_itself_and_can_be_cleared() {
    let mut app = App::with(&[("A", ToDo)]);
    app.key(CTRL, Key::F);
    app.write("nothing");
    app.click("Priority filter");
    app.click("Show High priorities");
    assert!(app.has("No cards match"));
    assert!(app.says("“nothing”"));
    assert!(app.says("Priority: High"));
    assert!(!app.says("Create the first card"));
    let buttons: Vec<_> = app.harness.query_all_by_label("Clear filters").collect();
    assert_eq!(buttons.len(), 2);
    buttons[1].click();
    drop(buttons);
    app.settle();
    assert!(!app.harness.state().logic().filter().is_active());
    assert!(app.has("A, Medium priority"));
}

#[test]
fn saving_a_card_out_of_the_filter_moves_focus_to_new_card() {
    let mut app = App::with(&[("A", ToDo)]);
    app.click("Priority filter");
    app.click("Show Medium priorities");
    app.click("A, Medium priority");
    app.click("Priority Low");
    app.click("Save");
    assert!(!app.says("A, "));
    assert!(app.harness.get_by_label("New card").is_focused());
}

#[test]
fn a_failed_save_is_reported_until_a_save_succeeds() {
    let mut app = App::with(&[("A", ToDo), ("X", Doing)]);
    app.break_saving();
    let target = app.card("X").center_bottom();
    app.drag("A", target);
    assert!(app.says("could not be saved to"));
    app.click("Dismiss");
    assert!(!app.says("could not be saved to"));
    app.click("Undo");
    assert!(
        app.says("could not be saved to"),
        "a new failure is shown again"
    );
    app.repair_saving();
    app.click("Redo");
    assert!(!app.says("could not be saved to"));
}

#[test]
fn closing_asks_only_when_the_last_save_failed() {
    let mut app = App::with(&[("A", ToDo)]);
    app.click("A, Medium priority");
    let cancelled = |commands: &[ViewportCommand]| commands.contains(&ViewportCommand::CancelClose);
    assert!(
        !cancelled(&app.request_close()),
        "an open editor does not stop closing"
    );
    app.break_saving();
    app.click("Delete");

    assert!(cancelled(&app.request_close()));
    assert!(app.says("Quit and lose the unsaved change?"));
    app.key(Modifiers::NONE, Key::Escape);
    assert!(!app.says("Quit and lose the unsaved change?"));

    assert!(cancelled(&app.request_close()));
    app.click("Quit");
    assert!(!cancelled(&app.request_close()));
}

#[test]
fn closing_also_asks_while_the_window_is_minimised() {
    let mut app = App::with(&[("A", ToDo)]);
    app.break_saving();
    app.click("A, Medium priority");
    app.click("Delete");
    // A minimised window gets no frames from eframe, only the logic of the application.
    let mut input = RawInput::default();
    let viewport = input.viewports.entry(input.viewport_id).or_default();
    viewport.events.push(ViewportEvent::Close);
    viewport.minimized = Some(true);
    let ctx = app.harness.ctx.clone();
    let output = ctx.run_logic(&input, |ctx| {
        let mut frame = eframe::Frame::_new_kittest();
        eframe::App::logic(app.harness.state_mut(), ctx, &mut frame);
    });
    let commands = &output.viewport_commands[&input.viewport_id];
    assert!(commands.contains(&ViewportCommand::CancelClose));
    assert!(commands.contains(&ViewportCommand::Minimized(false)));
    app.settle();
    assert!(app.says("Quit and lose the unsaved change?"));
}

#[test]
fn the_title_bar_closes_the_window_also_over_a_dialog() {
    let mut app = App::with(&[]);
    app.key(CTRL, Key::N);
    app.harness.get_by_label("Close").click();
    let mut closed = false;
    for _ in 0..5 {
        app.harness.step();
        closed |= app.commands().contains(&ViewportCommand::Close);
    }
    assert!(closed);
}

#[test]
fn the_title_bar_minimises_and_maximises_the_window() {
    let mut app = App::with(&[]);
    for (button, command) in [
        ("Minimise", ViewportCommand::Minimized(true)),
        ("Maximise", ViewportCommand::Maximized(true)),
    ] {
        app.harness.get_by_label(button).click();
        let sent = (0..5).any(|_| {
            app.harness.step();
            app.commands().contains(&command)
        });
        assert!(sent, "{button}");
    }
}

#[test]
fn the_priority_menu_works_with_the_keyboard_and_closes_without_a_choice() {
    let mut app = App::with(&[("A", ToDo)]);
    let priority = |app: &App| app.harness.state().logic().filter().priority;
    app.harness.get_by_label("Priority filter").focus();
    app.settle();
    app.key(Modifiers::NONE, Key::Enter);
    assert!(app.harness.get_by_label("Show All priorities").is_focused());
    app.key(Modifiers::NONE, Key::ArrowUp);
    app.key(Modifiers::NONE, Key::ArrowDown);
    app.key(Modifiers::NONE, Key::Enter);
    assert_eq!(priority(&app), PriorityFilter::ALL[1]);
    assert!(app.harness.get_by_label("Priority filter").is_focused());

    // The list takes the focus from wherever it is.
    app.harness.get_by_label("New card").focus();
    app.settle();
    app.click("Priority filter");
    assert!(app.harness.get_by_label("Show Low priorities").is_focused());
    app.click("Priority filter");
    assert!(!app.has("Show Low priorities"));

    // Escape and a press elsewhere close the list and keep the filter.
    app.key(Modifiers::NONE, Key::Enter);
    app.key(Modifiers::NONE, Key::Escape);
    assert!(!app.has("Show All priorities"));
    app.click("Priority filter");
    assert!(app.has("Show All priorities"));
    let outside = Pos2::new(30.0, 560.0);
    app.harness.drag_at(outside);
    app.harness.drop_at(outside);
    app.settle();
    assert!(!app.has("Show All priorities"));
    assert_eq!(priority(&app), PriorityFilter::ALL[1]);
}

#[test]
fn the_priority_menu_counts_every_arrow_key() {
    use Key::{ArrowDown as Down, ArrowUp as Up};
    let rows = ["All", "Low", "Medium", "High"].map(|label| format!("Show {label} priorities"));
    let press = |key, pressed| Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    // However the key events fall into frames, and with no idle frame in between.
    for keys_per_frame in 1..=3 {
        let mut app = App::with(&[("A", ToDo)]);
        app.click("Priority filter");
        let mut expected = 0;
        for keys in [Down, Down, Up, Down, Down, Up, Up, Up, Down].chunks(keys_per_frame) {
            for key in keys {
                expected = if *key == Down {
                    expected + 1
                } else {
                    expected - 1
                };
                let events = &mut app.harness.input_mut().events;
                events.extend([press(*key, true), press(*key, false)]);
            }
            app.harness.step();
        }
        app.settle();
        let row = app.harness.get_by_label(&rows[expected]);
        assert!(row.is_focused(), "{keys_per_frame} keys per frame");
    }
}

#[test]
fn only_the_title_bar_of_the_active_window_has_light_text() {
    let mut app = App::with(&[("A", ToDo)]);
    let (light, ink) = (Color32::WHITE, Color32::BLACK);
    assert_eq!(app.ink("Retroban"), light);
    app.click("A, Medium priority");
    assert_eq!(app.ink("Retroban"), ink);
    assert_eq!(app.ink("Edit card"), light);
    app.key(Modifiers::NONE, Key::Escape);
    assert_eq!(app.ink("Retroban"), light);
    app.harness.input_mut().focused = false;
    app.settle();
    assert_eq!(app.ink("Retroban"), ink);
}

#[test]
fn a_damaged_file_is_reported_with_its_copy() {
    let directory = tempfile::tempdir().unwrap();
    fs::create_dir(directory.path().join("data")).unwrap();
    fs::write(directory.path().join("data/board.json"), "{").unwrap();
    let mut app = App::start(directory);
    assert!(app.says("board.damaged-"));
    assert!(app.says("The board is empty"));
    app.click("Dismiss");
    assert!(!app.says("board.damaged-"));
}

#[test]
fn a_long_column_scrolls_with_its_scroller() {
    let cards: Vec<_> = (0..30).map(|i| (format!("Card {i:02}"), ToDo)).collect();
    let cards: Vec<_> = cards.iter().map(|(t, c)| (t.as_str(), *c)).collect();
    let mut app = App::with(&cards);
    let before = app.card("Card 01").top();
    app.click("Scroll To Do down");
    assert!(app.card("Card 01").top() < before - 10.0);
    app.click("Scroll To Do up");
    assert!((app.card("Card 01").top() - before).abs() < 1.0);
}

#[test]
fn every_scroll_bar_has_the_layout_of_its_desktop() {
    let cards: Vec<_> = (0..30).map(|i| (format!("Card {i:02}"), ToDo)).collect();
    let cards: Vec<_> = cards.iter().map(|(t, c)| (t.as_str(), *c)).collect();
    let mut app = App::with(&cards);
    for theme in ThemeMode::ALL {
        app.choose(theme);
        let (up, down) = (app.rect("Scroll To Do up"), app.rect("Scroll To Do down"));
        let card = app.card("Card 01");
        let left = up.right() < card.left();
        assert_eq!(left, theme == ThemeMode::NextStep, "{theme:?}");
        assert!(left || up.left() > card.right(), "{theme:?}");
        let paired = down.top() - up.bottom() < 3.0;
        let expected = matches!(theme, ThemeMode::NextStep | ThemeMode::Rhapsody);
        assert_eq!(paired, expected, "{theme:?}");
        app.click("Scroll To Do down");
        assert!(app.card("Card 01").top() < card.top(), "{theme:?}");
        app.click("Scroll To Do up");
    }
}

#[test]
fn the_second_arrows_of_beos_scroll_by_a_page() {
    let cards: Vec<_> = (0..60).map(|i| (format!("Card {i:02}"), ToDo)).collect();
    let cards: Vec<_> = cards.iter().map(|(t, c)| (t.as_str(), *c)).collect();
    let mut app = App::with(&cards);
    for theme in ThemeMode::ALL {
        app.choose(theme);
        assert_eq!(
            app.has("Scroll To Do page down"),
            theme == ThemeMode::BeOs,
            "{theme:?}"
        );
    }
    app.choose(ThemeMode::BeOs);
    let before = app.card("Card 00").top();
    app.click("Scroll To Do page down");
    assert!(app.card("Card 00").top() < before - 300.0);
    app.click("Scroll To Do page up");
    assert_eq!(app.card("Card 00").top(), before);
}

#[test]
fn the_end_of_a_long_press_on_an_arrow_scrolls_no_further() {
    let cards: Vec<_> = (0..90).map(|i| (format!("Card {i:02}"), ToDo)).collect();
    let cards: Vec<_> = cards.iter().map(|(t, c)| (t.as_str(), *c)).collect();
    let mut app = App::with(&cards);
    app.choose(ThemeMode::BeOs);
    let mut moved = Vec::new();
    for part in ["down", "page down"] {
        let arrow = app.rect(&format!("Scroll To Do {part}")).center();
        let start = app.card("Card 00").top();
        app.harness.drag_at(arrow);
        app.harness.run_steps(8);
        // What the last frame of the press asked for still comes.
        let held = app.card("Card 00").top();
        app.harness.drop_at(arrow);
        app.settle();
        let end = app.card("Card 00").top();
        assert!(held < start && held - end < (start - held) / 2.0, "{part}");
        moved.push(start - end);
        // A click scrolls again.
        app.click(&format!("Scroll To Do {part}"));
        assert!(app.card("Card 00").top() < end - 30.0, "{part}");
    }
    assert!(moved[1] > 2.0 * moved[0], "{moved:?}");
}

#[test]
fn a_list_without_room_for_its_rows_scrolls() {
    let mut app = App::with(&[]);
    app.harness.set_size(vec2(900.0, 300.0));
    app.settle();
    let window = app.harness.ctx.content_rect();
    let (first, last) = ("QNX Photon theme", "OS/2 PM theme");

    // With the wheel.
    app.click("Theme");
    assert!(window.contains_rect(app.rect(first)));
    assert!(!window.contains_rect(app.rect(last)));
    app.harness.hover_at(app.rect(first).center());
    app.harness.event(Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: vec2(0.0, -1000.0),
        phase: TouchPhase::Move,
        source: MouseWheelSource::Wheel,
        modifiers: Modifiers::NONE,
    });
    app.settle();
    assert!(window.contains_rect(app.rect(last)));
    app.click(last);
    assert_eq!(app.theme_file().load().theme, ThemeMode::Os2Pm);

    // It opens at the current row and follows the focus.
    app.click("Theme");
    assert!(window.contains_rect(app.rect(last)));
    for _ in 1..ThemeMode::ALL.len() {
        app.key(Modifiers::NONE, Key::ArrowUp);
    }
    assert!(app.harness.get_by_label(first).is_focused());
    let list = Rect::everything_below(app.rect("Theme").bottom()).intersect(window);
    assert!(list.contains_rect(app.rect(first)));
}

#[test]
fn the_list_of_themes_fits_the_smallest_window() {
    let least = retroban::interface::native_options()
        .viewport
        .min_inner_size;
    for theme in ThemeMode::ALL {
        let mut app = App::with(&[]);
        app.choose(theme);
        app.harness.set_size(least.unwrap());
        app.settle();
        app.click("Theme");
        let window = app.harness.ctx.content_rect();
        for row in ThemeMode::ALL {
            let row = app.rect(&format!("{} theme", row.name()));
            assert!(window.contains_rect(row), "{row:?} in {theme:?}");
        }
    }
}

#[test]
fn controls_have_roles_for_assistive_technology() {
    let mut app = App::with(&[("A", ToDo)]);
    app.click("A, Medium priority");
    let tree = &app.harness;
    tree.get_by_role_and_label(Role::Button, "Save");
    tree.get_by_role_and_label(Role::Button, "Close");
    tree.get_by_role_and_label(Role::RadioButton, "Priority Medium");
    tree.get_by_role_and_label(Role::TextInput, "Title");
    tree.get_by_role_and_label(Role::MultilineTextInput, "Description");
}

#[test]
fn tab_reaches_the_cards() {
    let mut app = App::with(&[("A", ToDo)]);
    let reached = (0..20).any(|_| {
        app.key(Modifiers::NONE, Key::Tab);
        app.card_focused("A")
    });
    assert!(reached);
}

#[test]
fn every_control_fits_the_default_window() {
    for theme in ThemeMode::ALL {
        controls_fit(theme);
    }
}

fn controls_fit(theme: ThemeMode) {
    let mut app = App::with(&[("A", ToDo)]);
    app.choose(theme);
    app.click("Priority filter");
    app.click("Show Medium priorities");
    app.click("Priority filter");
    let window = Rect::from_min_size(Pos2::ZERO, vec2(900.0, 600.0));
    for label in [
        "New card",
        "Search",
        "Priority filter",
        "Show All priorities",
        "Show High priorities",
        "Undo",
        "Redo",
        "Clear filters",
        "Appearance",
        "Theme",
        "Project",
    ] {
        assert!(window.contains_rect(app.rect(label)), "{label}");
    }
    // Two desktops leave the arrows out where there is nothing to scroll.
    let paired = matches!(theme, ThemeMode::NextStep | ThemeMode::Rhapsody);
    for label in ["Scroll To Do up", "Scroll Done down"] {
        assert_eq!(app.has(label), !paired, "{label} in {theme:?}");
        if !paired {
            assert!(window.contains_rect(app.rect(label)), "{label}");
        }
    }
    let toolbar = [
        "Project",
        "New card",
        "Search",
        "Priority filter",
        "Undo",
        "Redo",
        "Clear filters",
        "Appearance",
        "Theme",
    ];
    for pair in toolbar.windows(2) {
        let gap = app.rect(pair[1]).left() - app.rect(pair[0]).right();
        assert!(gap >= 4.0, "{pair:?} in {theme:?}");
    }
    app.click("New card");
    for label in [
        "Title",
        "Description",
        "Due date",
        "Clear date",
        "Cancel",
        "Save",
    ] {
        assert!(window.contains_rect(app.rect(label)), "{label}");
    }
}

/// The scales that screens are commonly set to.
const SCALES: [f32; 5] = [1.0, 1.25, 1.5, 1.75, 2.0];

fn looks() -> impl Iterator<Item = (f32, ThemeMode)> {
    SCALES
        .into_iter()
        .flat_map(|scale| ThemeMode::ALL.map(|theme| (scale, theme)))
}

impl App {
    /// Opens the editor of a card on a screen with the given scale.
    fn editing_at(scale: f32, theme: ThemeMode) -> Self {
        Self::editing_in(scale, theme, Appearance::Light)
    }

    fn editing_in(scale: f32, theme: ThemeMode, appearance: Appearance) -> Self {
        let mut app = Self::with(&[("A", ToDo)]);
        app.choose(theme);
        app.appear(appearance);
        app.harness.set_pixels_per_point(scale);
        app.settle();
        app.click("A, Medium priority");
        app
    }
}

#[test]
fn surfaces_and_lines_fill_whole_pixels_at_every_scale() {
    let both = looks().flat_map(|(scale, theme)| Appearance::ALL.map(|a| (scale, theme, a)));
    for (scale, theme, appearance) in both {
        let app = App::editing_in(scale, theme, appearance);
        let whole = |points: f32| ((points * scale).round() - points * scale).abs() < 0.01;
        let mut checked = 0;
        for clipped in &app.harness.output().shapes {
            if let Shape::Mesh(mesh) = &clipped.shape {
                for vertex in &mesh.vertices {
                    let pos = vertex.pos;
                    assert!(
                        whole(pos.x) && whole(pos.y),
                        "{} {} in {theme:?} at {scale}",
                        pos.x,
                        pos.y
                    );
                }
                checked += 1;
            }
            let Shape::Rect(shape) = &clipped.shape else {
                continue;
            };
            let filled = shape.fill != Color32::TRANSPARENT;
            if !filled && shape.stroke.is_empty() {
                continue;
            }
            let rect = shape.rect;
            for side in [rect.left(), rect.right(), rect.top(), rect.bottom()] {
                assert!(whole(side), "{rect:?} at {scale}");
            }
            assert!(whole(shape.stroke.width), "{shape:?} at {scale}");
            checked += 1;
        }
        assert!(checked > 80, "{checked} at {scale}");
    }
}

#[test]
fn the_text_cursor_stands_in_the_middle_of_its_field() {
    for (scale, theme) in looks() {
        let app = App::editing_at(scale, theme);
        let field = app.rect("Title");
        let shapes = &app.harness.output().shapes;
        let cursors: Vec<_> = shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                Shape::LineSegment { points, .. } if points[0].x == points[1].x => Some(*points),
                _ => None,
            })
            .collect();
        let [[top, bottom]] = cursors[..] else {
            panic!("{cursors:?} at {scale}");
        };
        let above = top.y - field.top();
        let below = field.bottom() - bottom.y;
        assert!(above > 0.0 && below > 0.0, "{above} {below} at {scale}");
        assert!(
            (above - below).abs() * scale <= 2.0,
            "{above} {below} at {scale}"
        );
    }
}

#[test]
fn a_chosen_theme_applies_at_once_and_is_kept_for_the_next_run() {
    let mut app = App::with(&[("A", ToDo), ("B", Doing)]);
    assert_eq!(app.title_bar(), Color32::from_rgb(0x4F, 0x7E, 0xD2));
    let board = app.directory.path().join("data/board.json");
    let before = fs::read(&board).unwrap();
    let saved = fs::metadata(&board).unwrap().modified().unwrap();
    for (theme, color) in [
        (ThemeMode::Irix, Color32::from_rgb(0x4A, 0x4C, 0x93)),
        (ThemeMode::NextStep, Color32::from_rgb(0x00, 0x00, 0x00)),
        (ThemeMode::Os2Warp, Color32::from_rgb(0x28, 0x00, 0xAA)),
        (ThemeMode::Windows3, Color32::from_rgb(0x00, 0x00, 0x80)),
        (
            ThemeMode::WindowsLonghorn,
            Color32::from_rgb(0x4F, 0x88, 0xD6),
        ),
        (ThemeMode::Rhapsody, Color32::from_rgb(0xAA, 0xAA, 0xAA)),
        (ThemeMode::System7, Color32::from_rgb(0xEE, 0xEE, 0xEE)),
        (ThemeMode::BeOs, Color32::from_rgb(0xD8, 0xD8, 0xD8)),
        (ThemeMode::MacSystem1, Color32::from_rgb(0xFF, 0xFF, 0xFF)),
        (ThemeMode::Windows2000, Color32::from_rgb(0x0A, 0x24, 0x6A)),
        (ThemeMode::MacPlatinum, Color32::from_rgb(0xDD, 0xDD, 0xDD)),
        (
            ThemeMode::AmigaWorkbench1,
            Color32::from_rgb(0x00, 0x50, 0xA0),
        ),
        (ThemeMode::Kde2, Color32::from_rgb(0x46, 0x70, 0xE9)),
        (
            ThemeMode::GnomeBluecurve,
            Color32::from_rgb(0x42, 0x65, 0xAD),
        ),
        (ThemeMode::WindowsXp, Color32::from_rgb(0x1A, 0x50, 0xB8)),
        (ThemeMode::Os2Pm, Color32::from_rgb(0x00, 0x6B, 0x8B)),
        (ThemeMode::Cde, Color32::from_rgb(0x2E, 0x7C, 0x84)),
    ] {
        app.choose(theme);
        assert_eq!(app.title_bar(), color);
        let appearance = Appearance::Light;
        assert_eq!(app.theme_file().load(), ThemeChoice { theme, appearance });
        assert!(app.harness.get_by_label("Theme").is_focused());
    }
    assert!(!app.harness.state().logic().can_undo());
    assert_eq!(fs::read(&board).unwrap(), before);
    assert_eq!(fs::metadata(&board).unwrap().modified().unwrap(), saved);

    let app = App::start(app.directory);
    assert_eq!(app.title_bar(), Color32::from_rgb(0x2E, 0x7C, 0x84));
    assert_eq!(app.titles(Doing), ["B"]);
}

#[test]
fn an_appearance_applies_at_once_and_is_kept_with_the_theme() {
    let mut app = App::with(&[("A", ToDo), ("B", Doing)]);
    let board = app.directory.path().join("data/board.json");
    let saved = fs::metadata(&board).unwrap().modified().unwrap();
    let names = [
        "Project",
        "New card",
        "Search",
        "Appearance",
        "Theme",
        "A, Medium priority",
    ];
    for (theme, color) in [
        (ThemeMode::QnxPhoton, 0x3E6DB3),
        (ThemeMode::Irix, 0x3F4189),
        (ThemeMode::Cde, 0x2A6E76),
        // Its bar is black in both appearances.
        (ThemeMode::NextStep, 0x000000),
        (ThemeMode::Os2Warp, 0x3A2BC4),
        (ThemeMode::Windows3, 0x2A3299),
        (ThemeMode::WindowsLonghorn, 0x3D6DB5),
        (ThemeMode::Rhapsody, 0x4A4A54),
        (ThemeMode::System7, 0x3A3A3A),
        (ThemeMode::BeOs, 0x2E2E2E),
        (ThemeMode::MacSystem1, 0x1C1C1C),
        (ThemeMode::Windows2000, 0x173A7A),
        (ThemeMode::MacPlatinum, 0x4A4A54),
        (ThemeMode::AmigaWorkbench1, 0x001A38),
        (ThemeMode::Kde2, 0x3458B8),
        (ThemeMode::GnomeBluecurve, 0x2E4A80),
        (ThemeMode::WindowsXp, 0x173F8F),
        (ThemeMode::Os2Pm, 0x00566E),
    ] {
        app.choose(theme);
        app.appear(Appearance::Light);
        let light = names.map(|name| app.rect(name));
        app.appear(Appearance::Dark);
        let [_, r, g, b] = u32::to_be_bytes(color);
        assert_eq!(app.title_bar(), Color32::from_rgb(r, g, b), "{theme:?}");
        assert_eq!(names.map(|name| app.rect(name)), light, "{theme:?}");
        let appearance = Appearance::Dark;
        assert_eq!(app.theme_file().load(), ThemeChoice { theme, appearance });
        assert!(app.harness.get_by_label("Appearance").is_focused());
    }
    // A theme keeps the appearance, and so does the next run.
    app.choose(ThemeMode::Cde);
    let dark = Color32::from_rgb(0x2A, 0x6E, 0x76);
    assert_eq!(app.title_bar(), dark);
    assert!(!app.harness.state().logic().can_undo());
    assert_eq!(fs::metadata(&board).unwrap().modified().unwrap(), saved);
    let app = App::start(app.directory);
    assert_eq!(app.title_bar(), dark);
}

#[test]
fn text_can_be_read_in_both_appearances() {
    fn light(color: Color32) -> f32 {
        let [r, g, b, _] = eframe::egui::Rgba::from(color).to_array();
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }
    fn contrast(a: Color32, b: Color32) -> f32 {
        let (a, b) = (light(a), light(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }
    for theme in ThemeMode::ALL {
        for appearance in Appearance::ALL {
            let mut app = App::with(&[("A", ToDo)]);
            app.choose(theme);
            app.appear(appearance);
            let grounds = [
                // Some have the title in a strip or on a tab of its own.
                ("Retroban", app.behind("Retroban")),
                ("A", app.ground("A, Medium priority")),
            ];
            for (text, ground) in grounds {
                let ratio = contrast(app.ink(text), ground);
                assert!(ratio > 3.5, "{text} in {theme:?} {appearance:?}: {ratio}");
            }
        }
    }
}

#[test]
fn a_theme_that_cannot_be_kept_still_applies_without_a_notice() {
    let mut app = App::with(&[]);
    app.break_saving();
    app.choose(ThemeMode::Irix);
    assert_eq!(app.title_bar(), Color32::from_rgb(0x4A, 0x4C, 0x93));
    assert!(!app.says("could not be"));
}

#[test]
fn a_theme_change_keeps_the_scroll_position() {
    let titles: Vec<_> = (0..30).map(|n| format!("Card {n}")).collect();
    let cards: Vec<_> = titles.iter().map(|title| (title.as_str(), ToDo)).collect();
    let mut app = App::with(&cards);
    for _ in 0..5 {
        app.click("Scroll To Do down");
    }
    let first = app.card("Card 0").top();
    assert!(first < 0.0, "{first}");
    app.choose(ThemeMode::Cde);
    let (moved, next) = (app.card("Card 0").top(), app.card("Card 1").top());
    assert!(next > moved);
    // Only the frame and the toolbar above the list may move it, by a few pixels.
    assert!((moved - first).abs() < 8.0, "{first} {moved}");
}

#[test]
fn ctrl_enter_saves_the_card_from_any_field() {
    let mut app = App::with(&[]);
    app.key(CTRL, Key::N);
    app.key(CTRL, Key::Enter);
    assert!(app.has("Save"), "a blank title cannot be saved");
    app.write("Quick");
    app.click("Description");
    app.write("Details");
    app.key(CTRL, Key::Enter);
    assert!(!app.has("Save"));
    let card = app.harness.state().logic().board().cards(ToDo)[0].clone();
    assert_eq!(card.title, "Quick");
    assert_eq!(card.description.as_deref(), Some("Details"));
    assert!(app.card_focused("Quick"));

    // Also for an existing card, and whatever button has the focus.
    app.click("Quick, Medium priority");
    app.write("er");
    app.harness.get_by_label("Cancel").focus();
    app.settle();
    app.key(CTRL, Key::Enter);
    assert_eq!(app.titles(ToDo), ["Quicker"]);
}

#[test]
fn the_dragged_card_is_painted_above_the_insertion_bar() {
    let mut app = App::with(&[("A", ToDo), ("B", Doing)]);
    let to = app.card("B").center_bottom() + vec2(0.0, 6.0);
    app.pick_up("A", to);
    let shapes = &app.harness.output().shapes;
    let bar = shapes.iter().position(|shape| {
        matches!(&shape.shape, Shape::Rect(bar)
            if bar.rect.height() == 4.0 && bar.fill == Color32::from_rgb(0x4F, 0x7E, 0xD2))
    });
    let card = shapes
        .iter()
        .rposition(|shape| matches!(&shape.shape, Shape::Text(text) if text.galley.text() == "A"));
    assert!(bar.is_some() && bar < card, "{bar:?} {card:?}");
}

#[test]
fn a_project_is_opened_with_the_chooser_and_reopened_from_the_menu() {
    let mut app = App::with(&[("A", ToDo)]);
    let work = app.board("Work", "W");
    app.pick("Open…");
    let request = app.answer(None);
    assert_eq!(request.folder, app.directory.path().join("data"));
    assert_eq!(app.project(), "board", "cancelling changes nothing");

    app.open(&work);
    assert_eq!(app.project(), "Work");
    assert!(app.has("W, Medium priority") && !app.has("A, Medium priority"));
    assert!(app.harness.get_by_label("Project").is_focused());

    app.pick("board in");
    assert_eq!(app.project(), "board");
    assert!(app.has("A, Medium priority"));
    assert!(app.harness.get_by_label("Project").is_focused());

    // The current project is the first row, and picking it changes nothing.
    app.harness.get_by_label("A, Medium priority").focus();
    app.click("Search");
    app.write("zzz");
    app.pick("board in");
    assert!(app.says("No cards match"));
    app.pick("Work in");
    assert!(!app.says("No cards match"), "a filter stays behind");
}

#[test]
fn a_new_project_replaces_a_file_only_after_the_chooser_asked_about_it() {
    let mut app = App::with(&[("A", ToDo)]);
    let home = app.directory.path().join("boards/Home");
    app.pick("New project…");
    assert_eq!(app.answer(Some(&home)).purpose, Purpose::Create);
    assert_eq!(app.project(), "Home");
    assert!(app.says("Create the first card"));
    assert!(home.with_extension("json").exists());

    let work = app.board("Work", "W");
    let before = fs::read(&work).unwrap();
    app.pick("New project…");
    app.answer(Some(&work.with_extension("")));
    assert_eq!(
        fs::read(&work).unwrap(),
        before,
        "nobody confirmed this file"
    );
    let again = app.answer(Some(&work));
    assert_eq!(again.name, "Work.json");
    assert_eq!(app.project(), "Work");
    assert_ne!(fs::read(&work).unwrap(), before);
}

#[test]
fn a_project_that_cannot_be_opened_is_reported_and_forgotten() {
    let mut app = App::with(&[("A", ToDo)]);
    let work = app.board("Work", "W");
    app.open(&work);
    app.pick("board in");
    fs::remove_file(&work).unwrap();
    app.pick("Work in");
    assert_eq!(app.project(), "board");
    assert!(app.says("Work.json could not be opened"));
    app.click("Dismiss");
    assert!(!app.says("could not be opened"));
    app.click("Project");
    assert!(!app.says("Work in"));
}

#[test]
fn leaving_a_project_asks_once_when_the_last_save_failed() {
    let mut app = App::with(&[("A", ToDo)]);
    let work = app.board("Work", "W");
    app.break_saving();
    app.click("A, Medium priority");
    app.click("Delete");
    assert!(app.says("could not be saved to"));

    app.pick("Open…");
    assert!(app.says("Leave this project and lose the unsaved change?"));
    app.click("Cancel");
    assert!(app.chooser.0.borrow().is_empty());
    assert!(app.harness.get_by_label("Project").is_focused());
    assert!(app.harness.state().logic().can_undo());

    app.pick("Open…");
    app.click("Leave");
    app.answer(Some(&work));
    assert_eq!(app.project(), "Work", "it is not asked again");
    assert!(!app.says("could not be saved to"));
}

#[test]
fn a_chosen_file_waits_until_the_card_editor_is_closed() {
    let mut app = App::with(&[("A", ToDo)]);
    let work = app.board("Work", "W");
    app.pick("Open…");
    app.click("A, Medium priority");
    app.answer(Some(&work));
    assert_eq!(app.project(), "board");
    app.write("B");
    app.key(CTRL, Key::Enter);
    assert_eq!(app.project(), "Work");
    let first = BoardFile::new(app.directory.path().join("data/board.json"));
    assert_eq!(first.load().board.cards(ToDo)[0].title, "AB");
}

#[test]
fn switching_the_project_scrolls_its_columns_to_the_top_and_keeps_the_look() {
    let titles: Vec<_> = (0..30).map(|n| format!("Card {n}")).collect();
    let cards: Vec<_> = titles.iter().map(|title| (title.as_str(), ToDo)).collect();
    let mut app = App::with(&cards);
    app.choose(ThemeMode::Cde);
    app.appear(Appearance::Dark);
    let top = app.card("Card 0").top();
    for _ in 0..5 {
        app.click("Scroll To Do down");
    }
    assert!(app.card("Card 0").top() < top);
    let copy = app.directory.path().join("copy.json");
    fs::copy(app.directory.path().join("data/board.json"), &copy).unwrap();
    app.open(&copy);
    assert_eq!(app.card("Card 0").top(), top);
    assert_eq!(app.title_bar(), Color32::from_rgb(0x2A, 0x6E, 0x76));
}

#[test]
fn short_names_are_shown_whole() {
    let cut_short = |app: &App, name: &str| {
        let shapes = app.harness.output().shapes.iter();
        let mut found = shapes.filter_map(|shape| match &shape.shape {
            Shape::Text(shape) if shape.galley.text() == name => Some(shape.galley.elided),
            _ => None,
        });
        let first = found
            .next()
            .unwrap_or_else(|| panic!("{name} is not shown"));
        first || found.any(|elided| elided)
    };
    let mut app = App::with(&[]);
    let project = app.board("Retroban", "W");
    app.open(&project);
    for theme in ThemeMode::ALL {
        app.choose(theme);
        assert!(!cut_short(&app, "Retroban"), "{theme:?}");
        // The button has the width of one name, the list that of all.
        app.click("Theme");
        let window = app.harness.ctx.content_rect();
        for row in ThemeMode::ALL {
            assert!(!cut_short(&app, row.name()), "{row:?} in {theme:?}");
            let rect = app.rect(&format!("{} theme", row.name()));
            assert!(window.contains_rect(rect), "{row:?} in {theme:?}: {rect:?}");
        }
        app.key(Modifiers::NONE, Key::Escape);
    }
}

#[test]
fn a_long_project_name_leaves_room_for_the_toolbar() {
    let mut app = App::with(&[]);
    let long = app.board("A rather long name for a project without any room", "W");
    app.open(&long);
    for theme in ThemeMode::ALL {
        app.choose(theme);
        // The least in the smallest window, with a name that is cut short.
        let width = app.rect("Search").width();
        assert!(width > 84.0, "{theme:?}: {width}");
        assert!(app.rect("Project").right() + 12.0 < app.rect("New card").left());
        assert!(app.rect("Theme").right() < 900.0);
    }
}

/// The buttons at the left and at the right of the title.
fn title_buttons(theme: ThemeMode) -> (&'static [&'static str], &'static [&'static str]) {
    match theme {
        ThemeMode::QnxPhoton
        | ThemeMode::WindowsLonghorn
        | ThemeMode::Windows2000
        | ThemeMode::Kde2
        | ThemeMode::GnomeBluecurve
        | ThemeMode::WindowsXp => (&["Window menu"], &["Minimise", "Maximise", "Close"]),
        ThemeMode::Irix | ThemeMode::Cde | ThemeMode::Windows3 | ThemeMode::Os2Pm => {
            (&["Window menu"], &["Minimise", "Maximise"])
        }
        ThemeMode::NextStep => (&["Minimise"], &["Close"]),
        ThemeMode::Os2Warp => (&["Window menu"], &["Close", "Minimise", "Maximise"]),
        ThemeMode::Rhapsody | ThemeMode::MacPlatinum => (&["Close"], &["Maximise", "Minimise"]),
        ThemeMode::System7 | ThemeMode::BeOs => (&["Close"], &["Maximise"]),
        ThemeMode::MacSystem1 => (&["Close"], &[]),
        ThemeMode::AmigaWorkbench1 => (&["Close"], &["Minimise", "Maximise"]),
    }
}

#[test]
fn every_title_bar_has_the_buttons_of_its_desktop() {
    for (scale, theme) in looks() {
        let mut app = App::with(&[]);
        app.choose(theme);
        app.harness.set_pixels_per_point(scale);
        app.settle();
        let (left, right) = title_buttons(theme);
        let names = ["Window menu", "Minimise", "Maximise", "Close"];
        for name in names {
            let expected = left.contains(&name) || right.contains(&name);
            assert_eq!(app.has(name), expected, "{name} in {theme:?}");
        }
        let width = app.harness.ctx.content_rect().width();
        let same = |a: f32, b: f32| (a - b).abs() < 0.01;
        let rects: Vec<_> = left
            .iter()
            .chain(right)
            .map(|name| app.rect(name))
            .collect();
        for (index, rect) in rects.iter().enumerate() {
            let side = if index < left.len() {
                rect.right() < 60.0
            } else if theme == ThemeMode::BeOs {
                // At the right end of the tab, which is as wide as the title needs.
                rect.left() > rects[0].right() + 40.0 && rect.right() < 200.0
            } else {
                rect.left() > width - 90.0
            };
            assert!(side, "{rect:?} in {theme:?} at {scale}");
            assert!(
                same(rect.width(), rects[0].width()) && same(rect.width(), rect.height()),
                "{rect:?} in {theme:?} at {scale}"
            );
        }
        let gaps: Vec<_> = rects[left.len()..]
            .windows(2)
            .map(|pair| pair[1].left() - pair[0].right())
            .collect();
        assert!(
            gaps.iter().all(|gap| same(*gap, gaps[0])),
            "{gaps:?} in {theme:?} at {scale}"
        );
    }
}

#[test]
fn only_presentation_manager_frames_its_window() {
    let frame = |app: &App| {
        let shapes = &app.harness.output().shapes;
        let window = app.harness.ctx.content_rect();
        shapes.iter().find_map(|shape| match &shape.shape {
            Shape::Rect(shape) if shape.rect == window && !shape.stroke.is_empty() => {
                Some(shape.stroke.color)
            }
            _ => None,
        })
    };
    for theme in ThemeMode::ALL {
        let mut app = App::with(&[]);
        app.choose(theme);
        if theme != ThemeMode::Os2Pm {
            assert_eq!(frame(&app), None, "{theme:?}");
            continue;
        }
        assert_eq!(frame(&app), Some(Color32::from_rgb(0xFF, 0xFF, 0x00)));
        app.harness.input_mut().focused = false;
        app.settle();
        assert_eq!(frame(&app), Some(Color32::from_rgb(0x80, 0x80, 0x80)));
    }
}

#[test]
fn the_window_menu_reaches_every_command_in_every_theme() {
    for theme in ThemeMode::ALL {
        for (row, command) in [
            ("Minimise the window", ViewportCommand::Minimized(true)),
            ("Maximise the window", ViewportCommand::Maximized(true)),
            ("Close the window", ViewportCommand::Close),
        ] {
            let mut app = App::with(&[]);
            app.choose(theme);
            for pressed in [true, false] {
                let pos = Pos2::new(300.0, 10.0);
                app.harness.event(Event::PointerMoved(pos));
                app.harness.event(Event::PointerButton {
                    pos,
                    button: PointerButton::Secondary,
                    pressed,
                    modifiers: Modifiers::NONE,
                });
            }
            app.settle();
            app.harness.get_by_label(row).click();
            let sent = (0..5).any(|_| {
                app.harness.step();
                app.commands().contains(&command)
            });
            assert!(sent, "{row} in {theme:?}");
            app.settle();
            assert!(!app.has(row), "{row} in {theme:?}");
        }
    }
}

#[test]
fn the_menu_box_opens_and_closes_the_window_menu() {
    let mut app = App::with(&[]);
    app.choose(ThemeMode::Windows3);
    app.click("Window menu");
    assert!(app.has("Close the window"));
    app.key(Modifiers::NONE, Key::Escape);
    assert!(!app.has("Close the window"));
}

#[test]
fn tab_moves_from_control_to_control_in_every_theme() {
    for theme in ThemeMode::ALL {
        let mut app = App::with(&[("A", ToDo)]);
        app.choose(theme);
        app.harness.get_by_label("Project").focus();
        app.settle();
        for label in ["New card", "Search", "Priority filter"] {
            app.key(Modifiers::NONE, Key::Tab);
            let control = app.harness.get_by_label(label);
            assert!(control.is_focused(), "{label} in {theme:?}");
        }
    }
}

#[test]
fn the_window_is_resized_at_its_edges_but_not_by_its_buttons() {
    use ResizeDirection::*;
    let resized_by = |theme: ThemeMode, pos: Pos2| {
        let mut app = App::with(&[]);
        app.choose(theme);
        app.harness.event(Event::PointerMoved(pos));
        app.harness.step();
        app.harness.event(Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        });
        app.harness.step();
        let outputs = app.harness.output().viewport_output.values();
        let mut commands = outputs.flat_map(|output| &output.commands);
        commands.find_map(|command| match command {
            ViewportCommand::BeginResize(direction) => Some(*direction),
            _ => None,
        })
    };
    for (x, y, direction) in [
        (300.0, 1.0, North),
        (300.0, 599.0, South),
        (1.0, 300.0, West),
        (899.0, 300.0, East),
        (1.0, 1.0, NorthWest),
        (1.0, 599.0, SouthWest),
        (899.0, 599.0, SouthEast),
    ] {
        let found = resized_by(ThemeMode::default(), Pos2::new(x, y));
        assert_eq!(found, Some(direction), "at {x}, {y}");
    }
    // The maximise button of this theme fills the corner.
    let corner = Pos2::new(898.0, 2.0);
    assert_eq!(resized_by(ThemeMode::Windows3, corner), None);
}

#[test]
fn the_window_has_the_icon_of_the_application() {
    let options = retroban::interface::native_options();
    let icon = options.viewport.icon.expect("an icon");
    assert_eq!((icon.width, icon.height), (128, 128));
    assert_eq!(options.viewport.app_id.as_deref(), Some("retroban"));
}
