use std::fmt;
use std::path::PathBuf;

use super::{
    AppFiles, Board, BoardFile, Card, CardFilter, CardId, Column, DamageReport, Loaded, Priority,
    PriorityFilter, Project, RecentProjects, UndoHistory, parse_due_date,
};

/// The fields of a card as the card editor holds them, not yet checked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CardDraft {
    pub title: String,
    pub description: String,
    pub priority: Priority,
    /// Empty, or a date written as `YYYY-MM-DD`.
    pub due_date: String,
    pub column: Column,
}

/// Why an operation left the board unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    BlankTitle,
    InvalidDueDate,
    UnknownCard,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::BlankTitle => "A title is required",
            Self::InvalidDueDate => "Not a real YYYY-MM-DD date",
            Self::UnknownCard => "The card does not exist",
        })
    }
}

impl std::error::Error for Refusal {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveFailure {
    pub file: PathBuf,
    pub error: String,
    /// Counts the failed saves of this run, so a new failure can be told from an old one.
    pub number: u32,
}

/// An attempt to open or create a project that left the current one as it was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectFailure {
    pub file: PathBuf,
    pub error: String,
    /// Whether the project was to be created rather than opened.
    pub creating: bool,
    /// Counts the failures of this run, so a new one can be told from an old one.
    pub number: u32,
}

impl CardDraft {
    pub fn of(card: &Card, column: Column) -> Self {
        Self {
            title: card.title.clone(),
            description: card.description.clone().unwrap_or_default(),
            priority: card.priority,
            due_date: card.due_date.map(|due| due.to_string()).unwrap_or_default(),
            column,
        }
    }

    pub fn title_problem(&self) -> Option<Refusal> {
        self.title.trim().is_empty().then_some(Refusal::BlankTitle)
    }

    pub fn due_date_problem(&self) -> Option<Refusal> {
        (!self.due_date.is_empty() && parse_due_date(&self.due_date).is_none())
            .then_some(Refusal::InvalidDueDate)
    }

    fn into_card(self, id: CardId) -> Result<Card, Refusal> {
        if let Some(problem) = self.title_problem().or_else(|| self.due_date_problem()) {
            return Err(problem);
        }
        Ok(Card {
            id,
            title: self.title.trim().to_owned(),
            description: (!self.description.trim().is_empty()).then_some(self.description),
            priority: self.priority,
            due_date: parse_due_date(&self.due_date),
        })
    }
}

/// Owns the current project with its board, and every operation on them.
pub struct BoardLogic {
    board: Board,
    filter: CardFilter,
    history: UndoHistory,
    project: Project,
    recent: RecentProjects,
    damage: Option<DamageReport>,
    save_failure: Option<SaveFailure>,
    failed_saves: u32,
    project_failure: Option<ProjectFailure>,
    failed_projects: u32,
}

impl BoardLogic {
    /// Opens the project that was open last, or the default one.
    pub fn start(files: &AppFiles) -> Self {
        let mut recent = RecentProjects::load(files.projects());
        recent.drop_missing();
        let last = recent.last().cloned();
        let mut logic = Self {
            board: Board::default(),
            filter: CardFilter::default(),
            history: UndoHistory::default(),
            project: Project::at(files.default_project()),
            recent,
            damage: None,
            save_failure: None,
            failed_saves: 0,
            project_failure: None,
            failed_projects: 0,
        };
        let reopened = last.is_some_and(|last| {
            last != logic.project && logic.open_project(last.path().to_owned())
        });
        if !reopened {
            logic.open_default();
        }
        logic
    }

    /// Presents the default project, also when its file cannot be read.
    fn open_default(&mut self) {
        let project = self.project.clone();
        let file = BoardFile::new(project.path());
        if matches!(project.path().try_exists(), Ok(false)) {
            // Every project has a file. There is no change to lose if this one
            // cannot be written yet, and the first change reports it.
            let _ = file.save(&Board::default());
        }
        let loaded = file.load();
        // It tells why the last project did not open.
        let failure = self.project_failure.take();
        self.present(project, loaded);
        self.project_failure = failure;
    }

    /// Makes the project of an existing file the current one. Returns whether it is.
    ///
    /// Otherwise the current project stays, and the failure tells why.
    pub fn open_project(&mut self, path: PathBuf) -> bool {
        let project = Project::at(path);
        let opened = if project.has_extension() {
            BoardFile::new(project.path())
                .open()
                .map_err(|error| error.to_string())
        } else {
            // Saving a board over some other kind of file would destroy it.
            Err("its name does not end in .json".to_owned())
        };
        match opened {
            Ok(loaded) => {
                self.present(project, loaded);
                true
            }
            Err(error) => {
                if project != self.project {
                    self.recent.forget(project.path());
                }
                self.fail(&project, error, false);
                false
            }
        }
    }

    /// Writes an empty board to a file, replacing it if it exists, and makes it the
    /// current project. Returns whether it is.
    pub fn new_project(&mut self, path: PathBuf) -> bool {
        let project = Project::named(path);
        let board = Board::default();
        match BoardFile::new(project.path()).save(&board) {
            Ok(()) => {
                let damage = None;
                self.present(project, Loaded { board, damage });
                true
            }
            Err(error) => {
                self.fail(&project, error.to_string(), true);
                false
            }
        }
    }

    fn present(&mut self, project: Project, loaded: Loaded) {
        self.recent.opened(&project);
        self.project = project;
        self.board = loaded.board;
        self.damage = loaded.damage;
        self.filter = CardFilter::default();
        self.history = UndoHistory::default();
        self.save_failure = None;
        self.project_failure = None;
    }

    fn fail(&mut self, project: &Project, error: String, creating: bool) {
        self.failed_projects += 1;
        self.project_failure = Some(ProjectFailure {
            file: project.path().to_owned(),
            error,
            creating,
            number: self.failed_projects,
        });
    }

    pub fn project(&self) -> &Project {
        &self.project
    }

    /// The projects that were open most recently, the current one first.
    pub fn recent_projects(&self) -> &[Project] {
        self.recent.list()
    }

    /// The failure of the last attempt to open or create a project, if it failed.
    pub fn project_failure(&self) -> Option<&ProjectFailure> {
        self.project_failure.as_ref()
    }

    pub fn board(&self) -> &Board {
        &self.board
    }

    pub fn filter(&self) -> &CardFilter {
        &self.filter
    }

    /// The report of a project file that was damaged when it was opened.
    pub fn damage(&self) -> Option<&DamageReport> {
        self.damage.as_ref()
    }

    /// The failure of the most recent save, or `None` when it succeeded.
    pub fn save_failure(&self) -> Option<&SaveFailure> {
        self.save_failure.as_ref()
    }

    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    /// Adds a card at the top of To Do, or at the end of another column the draft chose.
    pub fn create(&mut self, draft: CardDraft) -> Result<CardId, Refusal> {
        let column = draft.column;
        let id = CardId::fresh();
        let card = draft.into_card(id.clone())?;
        let mut next = self.board.clone();
        let cards = next.cards_mut(column);
        let index = match column {
            Column::ToDo => 0,
            _ => cards.len(),
        };
        cards.insert(index, card);
        self.commit(next);
        Ok(id)
    }

    /// Replaces a card's fields, and moves it to the end of the draft's column when
    /// that differs from its own, all as one step.
    pub fn edit(&mut self, id: &CardId, draft: CardDraft) -> Result<(), Refusal> {
        let (from, index) = self.board.position(id).ok_or(Refusal::UnknownCard)?;
        let to = draft.column;
        let card = draft.into_card(id.clone())?;
        let mut next = self.board.clone();
        if from == to {
            next.cards_mut(from)[index] = card;
        } else {
            next.cards_mut(from).remove(index);
            next.cards_mut(to).push(card);
        }
        self.commit(next);
        Ok(())
    }

    pub fn delete(&mut self, id: &CardId) -> Result<(), Refusal> {
        let (column, index) = self.board.position(id).ok_or(Refusal::UnknownCard)?;
        let mut next = self.board.clone();
        next.cards_mut(column).remove(index);
        self.commit(next);
        Ok(())
    }

    /// Moves a card to immediately before another card of `column`, or to its end.
    pub fn move_card(
        &mut self,
        id: &CardId,
        column: Column,
        before: Option<&CardId>,
    ) -> Result<(), Refusal> {
        let (from, index) = self.board.position(id).ok_or(Refusal::UnknownCard)?;
        if let Some(before) = before {
            match self.board.position(before) {
                Some((found, _)) if found == column => {}
                _ => return Err(Refusal::UnknownCard),
            }
            if before == id {
                return Ok(());
            }
        }
        let mut next = self.board.clone();
        let card = next.cards_mut(from).remove(index);
        let cards = next.cards_mut(column);
        let target = before
            .and_then(|before| cards.iter().position(|card| card.id == *before))
            .unwrap_or(cards.len());
        cards.insert(target, card);
        self.commit(next);
        Ok(())
    }

    /// Drops a dragged card before a visible card of `column`, or after the last one.
    ///
    /// A card dropped into the gap where it already stands among the visible cards
    /// stays put, even when hidden cards stand beside it.
    pub fn drop_card(
        &mut self,
        id: &CardId,
        column: Column,
        before: Option<&CardId>,
    ) -> Result<(), Refusal> {
        let mut visible = self.visible_cards(column);
        if visible.any(|card| card.id == *id) {
            let below = visible.next().map(|card| &card.id);
            if before == Some(id) || before == below {
                return Ok(());
            }
        }
        drop(visible);
        self.move_card(id, column, before)
    }

    pub fn undo(&mut self) {
        if self.history.undo(&mut self.board) {
            self.save();
        }
    }

    pub fn redo(&mut self) {
        if self.history.redo(&mut self.board) {
            self.save();
        }
    }

    pub fn set_search(&mut self, search: String) {
        self.filter.search = search;
    }

    pub fn set_priority_filter(&mut self, priority: PriorityFilter) {
        self.filter.priority = priority;
    }

    pub fn clear_filter(&mut self) {
        self.filter = CardFilter::default();
    }

    /// The cards of a column that the filter shows, in column order.
    pub fn visible_cards(&self, column: Column) -> impl Iterator<Item = &Card> {
        self.board
            .cards(column)
            .iter()
            .filter(|card| self.filter.matches(card))
    }

    pub fn column_count(&self, column: Column) -> usize {
        self.visible_cards(column).count()
    }

    pub fn is_visible(&self, id: &CardId) -> bool {
        self.board
            .card(id)
            .is_some_and(|card| self.filter.matches(card))
    }

    /// Whether an active filter leaves nothing to show.
    pub fn no_matches(&self) -> bool {
        self.filter.is_active()
            && Column::ALL
                .iter()
                .all(|column| self.column_count(*column) == 0)
    }

    /// Makes `next` the board as one step. A board that did not change is no step.
    fn commit(&mut self, next: Board) {
        if next == self.board {
            return;
        }
        self.history
            .record(std::mem::replace(&mut self.board, next));
        self.save();
    }

    fn save(&mut self) {
        if matches!(self.damage, Some(DamageReport::CopyFailed { .. })) {
            return;
        }
        self.save_failure = match BoardFile::new(self.project.path()).save(&self.board) {
            Ok(()) => None,
            Err(error) => {
                self.failed_saves += 1;
                Some(SaveFailure {
                    file: self.project.path().to_owned(),
                    error: error.to_string(),
                    number: self.failed_saves,
                })
            }
        };
    }
}
