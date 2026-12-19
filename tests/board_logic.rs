//! The board logic on its own, with no window.

use std::fs;

use chrono::NaiveDate;
use kanban_board::board::{
    AppFiles, Board, BoardFile, BoardLogic, CardDraft, CardId, Column, DamageReport, Priority,
    PriorityFilter, Refusal, parse_due_date,
};
use tempfile::TempDir;

use Column::{Doing, Done, ToDo};

struct Fixture {
    directory: TempDir,
    logic: BoardLogic,
}

impl Fixture {
    fn new() -> Self {
        let directory = tempfile::tempdir().unwrap();
        let logic = BoardLogic::start(&AppFiles::in_directory(directory.path()));
        Self { directory, logic }
    }

    /// A, B, C and D in To Do from top to bottom, and X in Doing.
    fn filled() -> (Self, [CardId; 5]) {
        let mut fixture = Self::new();
        let [d, c, b, a] = ["D", "C", "B", "A"].map(|title| fixture.create(title, ToDo));
        let x = fixture.create("X", Doing);
        (fixture, [a, b, c, d, x])
    }

    fn create(&mut self, title: &str, column: Column) -> CardId {
        self.logic
            .create(CardDraft {
                column,
                ..draft(title)
            })
            .unwrap()
    }

    fn titles(&self, column: Column) -> String {
        let cards = self.logic.board().cards(column).iter();
        cards.map(|card| card.title.as_str()).collect()
    }

    fn visible(&self, column: Column) -> String {
        let cards = self.logic.visible_cards(column);
        cards.map(|card| card.title.as_str()).collect()
    }

    fn saved(&self) -> Board {
        BoardFile::new(self.directory.path().join("board.json"))
            .load()
            .board
    }

    fn steps(&mut self) -> usize {
        let mut steps = 0;
        while self.logic.can_undo() {
            self.logic.undo();
            steps += 1;
        }
        for _ in 0..steps {
            self.logic.redo();
        }
        steps
    }
}

fn draft(title: &str) -> CardDraft {
    CardDraft {
        title: title.to_owned(),
        ..CardDraft::default()
    }
}

#[test]
fn new_card_goes_to_the_top_of_to_do_with_defaults() {
    let mut f = Fixture::new();
    f.create("old", ToDo);
    let id = f.logic.create(draft("  new ")).unwrap();
    let card = &f.logic.board().cards(ToDo)[0];
    assert_eq!((&card.id, card.title.as_str()), (&id, "new"));
    assert_eq!(card.priority, Priority::Medium);
    assert_eq!((&card.description, card.due_date), (&None, None));
}

#[test]
fn new_card_with_another_column_goes_to_its_end_in_one_step() {
    let (mut f, _) = Fixture::filled();
    f.create("Y", Doing);
    assert_eq!(f.titles(Doing), "XY");
    f.logic.undo();
    assert_eq!(f.titles(Doing), "X");
}

#[test]
fn refused_input_leaves_the_board_unchanged() {
    let (mut f, [a, ..]) = Fixture::filled();
    let before = f.logic.board().clone();
    let steps = f.steps();
    let ghost = CardId::from("ghost");
    let dated = |due: &str| CardDraft {
        due_date: due.to_owned(),
        ..draft("T")
    };
    assert_eq!(f.logic.create(draft(" \t")), Err(Refusal::BlankTitle));
    assert_eq!(f.logic.edit(&a, draft("")), Err(Refusal::BlankTitle));
    for due in [
        "2026-02-30",
        "2026-2-3",
        "tomorrow",
        " ",
        "+026-01-01",
        "2026/01/01",
    ] {
        assert_eq!(f.logic.edit(&a, dated(due)), Err(Refusal::InvalidDueDate));
    }
    assert_eq!(f.logic.edit(&ghost, draft("T")), Err(Refusal::UnknownCard));
    assert_eq!(f.logic.delete(&ghost), Err(Refusal::UnknownCard));
    assert_eq!(
        f.logic.move_card(&ghost, Done, None),
        Err(Refusal::UnknownCard)
    );
    assert_eq!(
        f.logic.move_card(&a, Done, Some(&ghost)),
        Err(Refusal::UnknownCard)
    );
    assert_eq!(*f.logic.board(), before);
    assert_eq!(f.steps(), steps);
}

#[test]
fn moves_within_and_between_columns() {
    let (mut f, [a, b, c, d, x]) = Fixture::filled();
    f.logic.move_card(&c, ToDo, Some(&a)).unwrap();
    assert_eq!(f.titles(ToDo), "CABD");
    f.logic.move_card(&c, ToDo, Some(&d)).unwrap();
    assert_eq!(f.titles(ToDo), "ABCD");
    f.logic.move_card(&a, ToDo, None).unwrap();
    assert_eq!(f.titles(ToDo), "BCDA");
    f.logic.move_card(&b, Doing, Some(&x)).unwrap();
    assert_eq!(
        (f.titles(ToDo), f.titles(Doing)),
        ("CDA".into(), "BX".into())
    );
    f.logic.move_card(&b, Done, None).unwrap();
    assert_eq!((f.titles(Doing), f.titles(Done)), ("X".into(), "B".into()));
}

#[test]
fn dropping_a_card_where_it_is_records_nothing_and_does_not_save() {
    let (mut f, [a, b, c, d, _]) = Fixture::filled();
    let steps = f.steps();
    fs::remove_file(f.directory.path().join("board.json")).unwrap();
    f.logic.move_card(&b, ToDo, Some(&b)).unwrap();
    f.logic.move_card(&b, ToDo, Some(&c)).unwrap();
    f.logic.move_card(&d, ToDo, None).unwrap();
    f.logic.drop_card(&a, ToDo, Some(&b)).unwrap();
    assert_eq!(f.titles(ToDo), "ABCD");
    assert!(!f.directory.path().join("board.json").exists());
    assert_eq!(f.steps(), steps);
}

#[test]
fn drops_under_a_filter_follow_the_full_order() {
    let (mut f, [_, b, _, d, x]) = Fixture::filled();
    // Only B, D and X stay visible.
    for (id, title) in [(&b, "B!"), (&d, "D!"), (&x, "X!")] {
        let column = f.logic.board().position(id).unwrap().0;
        let edited = CardDraft {
            column,
            ..draft(title)
        };
        f.logic.edit(id, edited).unwrap();
    }
    f.logic.set_search("!".into());
    assert_eq!(f.visible(ToDo), "B!D!");

    f.logic.drop_card(&x, ToDo, Some(&d)).unwrap();
    assert_eq!(f.titles(ToDo), "AB!CX!D!");
    f.logic.undo();
    f.logic.drop_card(&x, ToDo, None).unwrap();
    assert_eq!(f.titles(ToDo), "AB!CD!X!");
    f.logic.undo();

    // B dropped in its own visible gap does not jump over the hidden C.
    f.logic.drop_card(&b, ToDo, Some(&d)).unwrap();
    assert_eq!(f.titles(ToDo), "AB!CD!");
    f.logic.drop_card(&d, ToDo, Some(&b)).unwrap();
    assert_eq!(f.titles(ToDo), "AD!B!C");
}

#[test]
fn every_operation_is_one_step_that_undo_and_redo_walk() {
    let (mut f, [a, b, c, ..]) = Fixture::filled();
    let mut boards = vec![f.logic.board().clone()];
    let edited = CardDraft {
        title: "A2".into(),
        description: "text".into(),
        priority: Priority::High,
        due_date: "2026-12-18".into(),
        column: Done,
    };
    f.logic.edit(&a, edited).unwrap();
    boards.push(f.logic.board().clone());
    f.logic.delete(&b).unwrap();
    boards.push(f.logic.board().clone());
    f.logic.move_card(&c, Doing, None).unwrap();
    boards.push(f.logic.board().clone());
    f.create("new", ToDo);
    boards.push(f.logic.board().clone());

    for board in boards.iter().rev().skip(1) {
        f.logic.undo();
        assert_eq!(f.logic.board(), board);
        assert_eq!(f.saved(), *board);
    }
    assert_eq!(f.logic.board().position(&b), Some((ToDo, 1)));
    for board in boards.iter().skip(1) {
        f.logic.redo();
        assert_eq!(f.logic.board(), board);
        assert_eq!(f.saved(), *board);
    }
    assert!(!f.logic.can_redo());
    f.logic.redo();
    assert_eq!(f.logic.board(), boards.last().unwrap());
}

#[test]
fn a_new_change_clears_redo_and_a_filter_does_not() {
    let (mut f, [a, ..]) = Fixture::filled();
    f.logic.undo();
    f.logic.set_search("a".into());
    f.logic
        .set_priority_filter(PriorityFilter::Only(Priority::Low));
    assert!(f.logic.can_redo());
    f.logic.delete(&a).unwrap();
    assert!(!f.logic.can_redo());
}

#[test]
fn history_starts_empty_after_loading() {
    let (f, _) = Fixture::filled();
    let again = BoardLogic::start(&AppFiles::in_directory(f.directory.path()));
    assert_eq!(again.board(), f.logic.board());
    assert!(!again.can_undo() && !again.can_redo());
    assert!(!again.filter().is_active());
}

#[test]
fn filters_search_title_and_description_and_combine_with_priority() {
    let mut f = Fixture::new();
    let card = |title: &str, description: &str, priority, column| CardDraft {
        title: title.into(),
        description: description.into(),
        priority,
        column,
        ..CardDraft::default()
    };
    for draft in [
        card("Écrire REPORT", "", Priority::High, ToDo),
        card("Call", "about the report", Priority::Low, Doing),
        card("Report done", "", Priority::High, Done),
        card("Other", "", Priority::High, ToDo),
    ] {
        f.logic.create(draft).unwrap();
    }
    let counts = |f: &Fixture| Column::ALL.map(|column| f.logic.column_count(column));
    assert_eq!(counts(&f), [2, 1, 1]);
    f.logic.set_search("  rEpOrT ".into());
    assert_eq!(counts(&f), [1, 1, 1]);
    f.logic
        .set_priority_filter(PriorityFilter::Only(Priority::High));
    assert_eq!(counts(&f), [1, 0, 1]);
    f.logic.set_search("écr".into());
    assert_eq!(counts(&f), [1, 0, 0]);
    assert!(!f.logic.no_matches());
    f.logic.set_search("nothing".into());
    assert!(f.logic.no_matches());
    f.logic.clear_filter();
    assert_eq!(counts(&f), [2, 1, 1]);
    f.logic.set_search("   ".into());
    assert!(!f.logic.filter().is_active());
}

#[test]
fn only_unfinished_cards_due_before_today_are_overdue() {
    let mut f = Fixture::new();
    let today = NaiveDate::from_ymd_opt(2026, 12, 18).unwrap();
    for (due, column, overdue) in [
        ("2026-12-17", ToDo, true),
        ("2026-12-17", Doing, true),
        ("2026-12-17", Done, false),
        ("2026-12-18", ToDo, false),
        ("", ToDo, false),
    ] {
        let id = f
            .logic
            .create(CardDraft {
                due_date: due.into(),
                column,
                ..draft("T")
            })
            .unwrap();
        let card = f.logic.board().card(&id).unwrap();
        assert_eq!(card.is_overdue(column, today), overdue, "{due} {column:?}");
    }
    assert!(parse_due_date("2024-02-29").is_some());
}

#[test]
fn damaged_file_starts_empty_keeps_a_copy_and_still_saves() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("board.json");
    fs::write(&path, "{broken").unwrap();
    let mut logic = BoardLogic::start(&AppFiles::in_directory(directory.path()));
    assert!(logic.board().is_empty());
    let Some(DamageReport::CopyKept { copy, .. }) = logic.damage() else {
        panic!("{:?}", logic.damage());
    };
    assert_eq!(fs::read_to_string(copy).unwrap(), "{broken");
    logic.create(draft("T")).unwrap();
    assert_eq!(BoardFile::new(&path).load().board, *logic.board());
}

#[test]
fn failed_save_keeps_changes_in_memory_until_a_later_save_succeeds() {
    let directory = tempfile::tempdir().unwrap();
    let blocker = directory.path().join("data");
    let path = blocker.join("board.json");
    let mut logic = BoardLogic::start(&AppFiles::in_directory(&blocker));
    // A file where the directory should be makes every save fail.
    fs::remove_dir_all(&blocker).unwrap();
    fs::write(&blocker, "").unwrap();
    logic.create(draft("one")).unwrap();
    let failure = logic.save_failure().unwrap();
    assert_eq!((&failure.file, failure.number), (&path, 1));
    assert_eq!(logic.column_count(ToDo), 1);

    fs::remove_file(&blocker).unwrap();
    logic.create(draft("two")).unwrap();
    assert_eq!(logic.save_failure(), None);
    assert_eq!(BoardFile::new(&path).load().board, *logic.board());
}

#[cfg(unix)]
#[test]
fn damaged_file_without_a_copy_is_never_touched() {
    use std::os::unix::fs::PermissionsExt;

    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("board.json");
    fs::write(&path, "{broken").unwrap();
    let permit = |mode| fs::set_permissions(directory.path(), fs::Permissions::from_mode(mode));
    permit(0o500).unwrap();
    if fs::write(directory.path().join("probe"), "").is_ok() {
        return; // Running as root, where permissions stop nothing.
    }
    let mut logic = BoardLogic::start(&AppFiles::in_directory(directory.path()));
    permit(0o700).unwrap();
    assert!(matches!(
        logic.damage(),
        Some(DamageReport::CopyFailed { .. })
    ));
    logic.create(draft("T")).unwrap();
    assert_eq!(logic.column_count(ToDo), 1);
    assert_eq!(logic.save_failure(), None);
    assert_eq!(fs::read_to_string(&path).unwrap(), "{broken");
}

/// A folder of the user's with one project, Work, that holds the card W.
fn work(fixture: &Fixture) -> std::path::PathBuf {
    let path = fixture.directory.path().join("boards/Work.json");
    let mut other = Fixture::new();
    other.create("W", Doing);
    BoardFile::new(&path).save(other.logic.board()).unwrap();
    path
}

fn names(logic: &BoardLogic) -> Vec<String> {
    let recent = logic.recent_projects().iter();
    recent.map(|project| project.name()).collect()
}

#[test]
fn opening_a_project_presents_its_board_and_starts_afresh() {
    let (mut f, _) = Fixture::filled();
    let first = f.logic.board().clone();
    let path = work(&f);
    f.logic.set_search("A".to_owned());
    f.logic
        .set_priority_filter(PriorityFilter::Only(Priority::High));

    assert!(f.logic.open_project(path.clone()));
    assert_eq!(f.logic.project().name(), "Work");
    assert_eq!(
        (f.titles(ToDo), f.titles(Doing)),
        (String::new(), "W".into())
    );
    assert!(!f.logic.filter().is_active());
    assert!(!f.logic.can_undo() && !f.logic.can_redo());
    assert_eq!(names(&f.logic), ["Work", "board"]);

    f.create("N", ToDo);
    assert_eq!(f.saved(), first, "the other project keeps its file");
    let stored = BoardFile::new(&path).load().board;
    assert_eq!(stored, *f.logic.board());
    assert!(f.logic.open_project(path));
    assert_eq!(*f.logic.board(), stored);
}

#[test]
fn a_new_project_is_an_empty_file_at_once() {
    let (mut f, _) = Fixture::filled();
    let typed = f.directory.path().join("boards/Home");
    assert!(f.logic.new_project(typed));
    let path = f.directory.path().join("boards/Home.json");
    assert_eq!(f.logic.project().path(), path);
    assert!(f.logic.board().is_empty() && !f.logic.can_undo());
    let loaded = BoardFile::new(&path).open().unwrap();
    assert!(loaded.board.is_empty() && loaded.damage.is_none());
}

#[test]
fn a_project_that_cannot_be_opened_changes_nothing() {
    let (mut f, _) = Fixture::filled();
    let path = work(&f);
    assert!(f.logic.open_project(path.clone()));
    assert!(f.logic.open_project(f.directory.path().join("board.json")));
    let board = f.logic.board().clone();

    fs::remove_file(&path).unwrap();
    assert!(!f.logic.open_project(path.clone()));
    assert_eq!(f.logic.project().name(), "board");
    assert_eq!(*f.logic.board(), board);
    assert_eq!(f.logic.project_failure().unwrap().file, path);
    assert_eq!(names(&f.logic), ["board"], "it is forgotten");

    // A file of another kind is neither read nor ever written.
    let notes = f.directory.path().join("notes.txt");
    fs::write(&notes, "keep me").unwrap();
    assert!(!f.logic.open_project(notes.clone()));
    f.create("more", ToDo);
    assert_eq!(fs::read_to_string(&notes).unwrap(), "keep me");

    // The folder cannot be made where there is a file.
    assert!(!f.logic.new_project(notes.join("x.json")));
    assert!(f.logic.project_failure().unwrap().creating);
    assert_eq!(f.logic.project().name(), "board");
}

#[test]
fn a_damaged_project_opens_empty_with_a_copy_named_after_it() {
    let mut f = Fixture::new();
    let path = f.directory.path().join("Work.json");
    fs::write(&path, "{broken").unwrap();
    assert!(f.logic.open_project(path));
    let Some(DamageReport::CopyKept { copy, .. }) = f.logic.damage() else {
        panic!("{:?}", f.logic.damage());
    };
    let name = copy.file_name().unwrap().to_str().unwrap();
    assert!(name.starts_with("Work.damaged-"), "{name}");
    assert!(f.logic.open_project(f.directory.path().join("board.json")));
    assert_eq!(f.logic.damage(), None);
}

#[test]
fn a_start_reopens_the_last_project_or_the_default_one() {
    let mut f = Fixture::new();
    let files = AppFiles::in_directory(f.directory.path());
    assert!(files.default_project().exists(), "every project has a file");
    let path = work(&f);
    assert!(f.logic.open_project(path.clone()));
    assert_eq!(BoardLogic::start(&files).project().path(), path);

    fs::remove_file(&path).unwrap();
    let logic = BoardLogic::start(&files);
    assert_eq!(logic.project().path(), files.default_project());
    assert_eq!(names(&logic), ["board"]);
    assert_eq!(logic.project_failure(), None);

    fs::write(files.projects(), "not json").unwrap();
    let logic = BoardLogic::start(&files);
    assert_eq!(logic.project().path(), files.default_project());
}

#[test]
fn a_record_that_cannot_be_written_still_holds_for_the_run() {
    let mut f = Fixture::new();
    let path = work(&f);
    let record = f.directory.path().join("projects.json");
    fs::remove_file(&record).unwrap();
    fs::create_dir(&record).unwrap();
    assert!(f.logic.open_project(path));
    assert_eq!(names(&f.logic), ["Work", "board"]);
    assert_eq!(f.logic.project_failure(), None);
}
