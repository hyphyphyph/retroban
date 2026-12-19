use std::collections::HashSet;
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use chrono::{Local, NaiveDateTime};
use serde::{Deserialize, Serialize};

use super::{Board, Card, CardId, Column, Priority, Project, parse_due_date};

const VERSION: f64 = 1.0;

/// The JSON file that stores the board of one project.
#[derive(Clone, Debug)]
pub struct BoardFile {
    path: PathBuf,
}

/// What opening a project found on the disk.
#[derive(Debug)]
pub struct Loaded {
    pub board: Board,
    pub damage: Option<DamageReport>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DamageReport {
    /// The damaged file was copied to `copy`, so the board file may be replaced.
    CopyKept { file: PathBuf, copy: PathBuf },
    /// No copy could be written, so the damaged file must not be touched.
    CopyFailed { file: PathBuf, error: String },
}

impl BoardFile {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn load(&self) -> Loaded {
        self.load_at(Local::now().naive_local())
    }

    /// Loads the board; `now` names the copy of a damaged file.
    fn load_at(&self, now: NaiveDateTime) -> Loaded {
        match fs::read(&self.path) {
            Ok(content) => self.decode_at(&content, now),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Loaded {
                board: Board::default(),
                damage: None,
            },
            Err(error) => Loaded {
                board: Board::default(),
                damage: Some(DamageReport::CopyFailed {
                    file: self.path.clone(),
                    error: error.to_string(),
                }),
            },
        }
    }

    /// Loads the board of a file that must exist and be readable.
    pub fn open(&self) -> io::Result<Loaded> {
        let content = fs::read(&self.path)?;
        Ok(self.decode_at(&content, Local::now().naive_local()))
    }

    fn decode_at(&self, content: &[u8], now: NaiveDateTime) -> Loaded {
        if let Some(board) = decode(content) {
            return Loaded {
                board,
                damage: None,
            };
        }
        let file = self.path.clone();
        let damage = match self.keep_copy(content, now) {
            Ok(copy) => DamageReport::CopyKept { file, copy },
            Err(error) => DamageReport::CopyFailed {
                file,
                error: error.to_string(),
            },
        };
        Loaded {
            board: Board::default(),
            damage: Some(damage),
        }
    }

    /// Replaces the board file as a whole, or leaves the previous one as it was.
    pub fn save(&self, board: &Board) -> io::Result<()> {
        let result = self
            .write_temporary(board)
            .and_then(|()| self.replace_with_temporary());
        if result.is_err() {
            // Only the leftover is lost; the error that matters is already in `result`.
            let _ = fs::remove_file(self.temporary_path());
        }
        result
    }

    /// The first half of a save: the complete content, flushed beside the board file.
    fn write_temporary(&self, board: &Board) -> io::Result<()> {
        fs::create_dir_all(self.directory())?;
        let mut file = File::create(self.temporary_path())?;
        file.write_all(&encode(board)?)?;
        file.sync_all()
    }

    /// The second half of a save: one rename.
    fn replace_with_temporary(&self) -> io::Result<()> {
        fs::rename(self.temporary_path(), &self.path)?;
        // The board is already in place. Syncing the directory only makes the rename
        // durable sooner, and some file systems refuse it.
        if let Ok(directory) = File::open(self.directory()) {
            let _ = directory.sync_all();
        }
        Ok(())
    }

    fn keep_copy(&self, content: &[u8], now: NaiveDateTime) -> io::Result<PathBuf> {
        let name = Project::at(&self.path).name();
        let stamp = now.format("%Y-%m-%d-%H%M%S");
        let mut attempt = 1;
        loop {
            let copy_name = match attempt {
                1 => format!("{name}.damaged-{stamp}.json"),
                n => format!("{name}.damaged-{stamp}-{n}.json"),
            };
            let copy = self.directory().join(copy_name);
            match OpenOptions::new().write(true).create_new(true).open(&copy) {
                Ok(mut file) => {
                    let written = file.write_all(content).and_then(|()| file.sync_all());
                    if let Err(error) = written {
                        let _ = fs::remove_file(&copy);
                        return Err(error);
                    }
                    return Ok(copy);
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => attempt += 1,
                Err(error) => return Err(error),
            }
        }
    }

    fn directory(&self) -> &Path {
        match self.path.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => parent,
            _ => Path::new("."),
        }
    }

    fn temporary_path(&self) -> PathBuf {
        let mut name = OsString::from(self.path.as_os_str());
        name.push(".tmp");
        name.into()
    }
}

#[derive(Serialize, Deserialize)]
struct FileBoard {
    version: serde_json::Number,
    columns: Vec<FileColumn>,
}

#[derive(Serialize, Deserialize)]
struct FileColumn {
    key: Column,
    cards: Vec<FileCard>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct FileCard {
    id: CardId,
    title: String,
    description: Option<String>,
    priority: Priority,
    due_date: Option<String>,
}

fn encode(board: &Board) -> io::Result<Vec<u8>> {
    let columns = Column::ALL.map(|key| FileColumn {
        key,
        cards: board
            .cards(key)
            .iter()
            .map(|card| FileCard {
                id: card.id.clone(),
                title: card.title.clone(),
                description: card.description.clone(),
                priority: card.priority,
                due_date: card.due_date.map(|due| due.format("%Y-%m-%d").to_string()),
            })
            .collect(),
    });
    let file = FileBoard {
        version: 1.into(),
        columns: columns.into(),
    };
    let mut content = serde_json::to_vec_pretty(&file)?;
    content.push(b'\n');
    Ok(content)
}

/// Reads a board, or `None` when the content is not JSON or breaks the format.
fn decode(content: &[u8]) -> Option<Board> {
    let file: FileBoard = serde_json::from_slice(content).ok()?;
    if file.version.as_f64() != Some(VERSION) || file.columns.len() != Column::ALL.len() {
        return None;
    }
    let mut board = Board::default();
    let mut columns = HashSet::new();
    let mut ids = HashSet::new();
    for column in file.columns {
        if !columns.insert(column.key) {
            return None;
        }
        for card in column.cards {
            if card.title.trim().is_empty() || !ids.insert(card.id.clone()) {
                return None;
            }
            let due_date = match card.due_date {
                Some(text) => Some(parse_due_date(&text)?),
                None => None,
            };
            board.cards_mut(column.key).push(Card {
                id: card.id,
                title: card.title,
                description: card.description,
                priority: card.priority,
                due_date,
            });
        }
    }
    Some(board)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn store() -> (tempfile::TempDir, BoardFile) {
        let directory = tempfile::tempdir().unwrap();
        let file = BoardFile::new(directory.path().join("kanban-board/board.json"));
        (directory, file)
    }

    fn board(titles: &[&str]) -> Board {
        let mut board = Board::default();
        for title in titles {
            board.cards_mut(Column::Doing).push(Card {
                id: CardId::from(*title),
                title: (*title).to_owned(),
                description: Some("First line\nsecond “line”".to_owned()),
                priority: Priority::High,
                due_date: NaiveDate::from_ymd_opt(2026, 12, 18),
            });
        }
        board
    }

    fn write(file: &BoardFile, content: &str) {
        fs::create_dir_all(file.directory()).unwrap();
        fs::write(file.path(), content).unwrap();
    }

    fn now() -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, 18)
            .unwrap()
            .and_hms_opt(10, 15, 0)
            .unwrap()
    }

    #[test]
    fn missing_file_gives_an_empty_board() {
        let (_directory, file) = store();
        let loaded = file.load();
        assert!(loaded.board.is_empty());
        assert_eq!(loaded.damage, None);
        assert!(!file.path().exists());
    }

    #[test]
    fn saved_board_is_restored_in_order() {
        let (_directory, file) = store();
        let saved = board(&["b", "a", "c"]);
        file.save(&saved).unwrap();
        let loaded = file.load();
        assert_eq!(loaded.board, saved);
        assert_eq!(loaded.damage, None);
        assert!(!file.temporary_path().exists());
    }

    #[test]
    fn file_has_the_documented_shape() {
        let json: serde_json::Value =
            serde_json::from_slice(&encode(&board(&["a"])).unwrap()).unwrap();
        assert_eq!(
            json,
            serde_json::json!({
                "version": 1,
                "columns": [
                    {"key": "to-do", "cards": []},
                    {"key": "doing", "cards": [{
                        "id": "a",
                        "title": "a",
                        "description": "First line\nsecond “line”",
                        "priority": "high",
                        "dueDate": "2026-12-18",
                    }]},
                    {"key": "done", "cards": []},
                ],
            })
        );
    }

    #[test]
    fn columns_match_by_key_and_optional_or_unknown_fields_are_tolerated() {
        let board = decode(
            br#"{"version": 1, "theme": "x", "columns": [
                {"key": "done", "cards": [], "name": "Finished"},
                {"key": "to-do", "cards": [{"id": "1", "title": "T", "priority": "low", "x": 1}]},
                {"key": "doing", "cards": []}]}"#,
        )
        .unwrap();
        let card = &board.cards(Column::ToDo)[0];
        assert_eq!((&card.description, card.due_date), (&None, None));
    }

    #[test]
    fn content_that_breaks_the_format_is_damaged() {
        let empty = r#"{"key":"doing","cards":[]},{"key":"done","cards":[]}"#;
        let with_cards = |cards: &str| {
            format!(r#"{{"version":1,"columns":[{{"key":"to-do","cards":[{cards}]}},{empty}]}}"#)
        };
        let good = r#"{"id":"1","title":"T","priority":"low"}"#;
        assert!(decode(with_cards(good).as_bytes()).is_some());

        let damaged = [
            String::new(),
            "not json".to_owned(),
            with_cards(good).replace("\"version\":1", "\"version\":2"),
            with_cards(good).replace("\"version\":1", "\"version\":\"1\""),
            with_cards(good).replace("\"version\":1,", ""),
            r#"{"version":1}"#.to_owned(),
            with_cards(good).replace("to-do", "later"),
            with_cards(good).replace("to-do", "doing"),
            format!(r#"{{"version":1,"columns":[{empty}]}}"#),
            with_cards(r#"{"id":"1","title":"  ","priority":"low"}"#),
            with_cards(r#"{"id":"1","priority":"low"}"#),
            with_cards(r#"{"id":"1","title":"T","priority":"urgent"}"#),
            with_cards(r#"{"id":"1","title":"T"}"#),
            with_cards(r#"{"id":"1","title":"T","priority":"low","dueDate":"2026-02-30"}"#),
            with_cards(r#"{"id":"1","title":"T","priority":"low","dueDate":"2026-2-3"}"#),
            with_cards(r#"{"id":"1","title":"T","priority":"low","dueDate":""}"#),
            with_cards(&format!("{good},{good}")),
        ];
        for content in damaged {
            assert!(decode(content.as_bytes()).is_none(), "accepted: {content}");
        }
    }

    #[test]
    fn damaged_file_is_copied_and_copies_are_never_overwritten() {
        let (_directory, file) = store();
        for (content, name) in [
            ("first", "board.damaged-2026-12-18-101500.json"),
            ("second", "board.damaged-2026-12-18-101500-2.json"),
        ] {
            write(&file, content);
            let loaded = file.load_at(now());
            let copy = file.directory().join(name);
            assert!(loaded.board.is_empty());
            assert_eq!(
                loaded.damage,
                Some(DamageReport::CopyKept {
                    file: file.path().to_owned(),
                    copy: copy.clone()
                })
            );
            assert_eq!(fs::read_to_string(copy).unwrap(), content);
            assert_eq!(fs::read_to_string(file.path()).unwrap(), content);
        }
        let first = file
            .directory()
            .join("board.damaged-2026-12-18-101500.json");
        assert_eq!(fs::read_to_string(first).unwrap(), "first");
    }

    #[test]
    fn save_interrupted_before_replacement_keeps_the_previous_file() {
        let (_directory, file) = store();
        let previous = board(&["previous"]);
        file.save(&previous).unwrap();
        file.write_temporary(&board(&["next"])).unwrap();
        assert_eq!(file.load().board, previous);
        // The leftover does not stop the next save.
        file.save(&board(&["later"])).unwrap();
        assert_eq!(file.load().board, board(&["later"]));
    }
}
