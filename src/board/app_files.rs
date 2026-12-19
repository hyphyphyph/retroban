use std::fs;
use std::path::{Path, PathBuf};

use super::RecentProjects;

const NAME: &str = "retroban";
/// What the application, and so its directory, was called at first.
const OLD_NAME: &str = "kanban-board";

/// The directory where the application keeps its own files.
#[derive(Clone, Debug)]
pub struct AppFiles {
    directory: PathBuf,
}

impl AppFiles {
    /// `$XDG_DATA_HOME/retroban`, or the same below `~/.local/share`.
    pub fn locate() -> Option<Self> {
        // The XDG specification says that a relative path is to be ignored.
        let data = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .or_else(|| Some(std::env::home_dir()?.join(".local/share")))?;
        Some(Self::below(&data))
    }

    /// The directory in `data`. One with the old name is moved there first, with the
    /// boards in it, and is used as it is when that fails.
    fn below(data: &Path) -> Self {
        let directory = data.join(NAME);
        let old = data.join(OLD_NAME);
        if directory.exists() || !old.is_dir() {
            return Self::in_directory(directory);
        }
        if fs::rename(&old, &directory).is_err() {
            return Self::in_directory(old);
        }
        let files = Self::in_directory(directory);
        RecentProjects::load(files.projects()).moved(&old, &files.directory);
        files
    }

    pub fn in_directory(directory: impl Into<PathBuf>) -> Self {
        Self {
            directory: directory.into(),
        }
    }

    /// The file of the project that opens when there is none to reopen.
    pub fn default_project(&self) -> PathBuf {
        self.directory.join("board.json")
    }

    /// The record of the recent projects.
    pub fn projects(&self) -> PathBuf {
        self.directory.join("projects.json")
    }

    /// The stored theme choice.
    pub fn theme(&self) -> PathBuf {
        self.directory.join("theme.json")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Project;

    #[test]
    fn a_directory_with_the_old_name_is_moved_with_its_projects() {
        let data = tempfile::tempdir().unwrap();
        let old = AppFiles::in_directory(data.path().join(OLD_NAME));
        let elsewhere = Project::at(data.path().join("Work.json"));
        let mut recent = RecentProjects::load(old.projects());
        recent.opened(&elsewhere);
        recent.opened(&Project::at(old.default_project()));
        fs::write(old.default_project(), "a board").unwrap();

        for _ in 0..2 {
            let files = AppFiles::below(data.path());
            assert_eq!(files.directory, data.path().join(NAME));
            assert!(!old.directory.exists());
            let board = fs::read_to_string(files.default_project()).unwrap();
            assert_eq!(board, "a board");
            let moved = Project::at(files.default_project());
            let recent = RecentProjects::load(files.projects());
            assert_eq!(recent.last(), Some(&moved));
            assert_eq!(recent.list(), [moved, elsewhere.clone()]);
        }
    }

    #[test]
    fn a_directory_with_the_old_name_stays_when_there_is_a_new_one() {
        let data = tempfile::tempdir().unwrap();
        for name in [OLD_NAME, NAME] {
            fs::create_dir(data.path().join(name)).unwrap();
        }
        let files = AppFiles::below(data.path());
        assert_eq!(files.directory, data.path().join(NAME));
        assert!(data.path().join(OLD_NAME).is_dir());
    }
}
