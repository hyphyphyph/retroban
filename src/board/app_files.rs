use std::path::PathBuf;

/// The directory where the application keeps its own files.
#[derive(Clone, Debug)]
pub struct AppFiles {
    directory: PathBuf,
}

impl AppFiles {
    /// `$XDG_DATA_HOME/kanban-board`, or the same below `~/.local/share`.
    pub fn locate() -> Option<Self> {
        // The XDG specification says that a relative path is to be ignored.
        let data = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .or_else(|| Some(std::env::home_dir()?.join(".local/share")))?;
        Some(Self::in_directory(data.join("kanban-board")))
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
