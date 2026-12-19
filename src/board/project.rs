use std::ffi::OsString;
use std::path::{Path, PathBuf};

const EXTENSION: &str = "json";

/// One board kept in a JSON file, known by the path of that file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    path: PathBuf,
}

impl Project {
    pub fn at(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        Self {
            path: std::path::absolute(&path).unwrap_or(path),
        }
    }

    /// The project for a name that the user typed, which may lack the extension.
    pub fn named(path: impl Into<PathBuf>) -> Self {
        let project = Self::at(path);
        if project.has_extension() {
            return project;
        }
        let mut path = OsString::from(project.path);
        path.push(".");
        path.push(EXTENSION);
        Self { path: path.into() }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn has_extension(&self) -> bool {
        let extension = self.path.extension();
        extension.is_some_and(|extension| extension.eq_ignore_ascii_case(EXTENSION))
    }

    /// The file name without the extension.
    pub fn name(&self) -> String {
        let name = if self.has_extension() {
            self.path.file_stem()
        } else {
            self.path.file_name()
        };
        name.unwrap_or_default().to_string_lossy().into_owned()
    }

    /// The folder that holds the file.
    pub fn folder(&self) -> &Path {
        self.path.parent().unwrap_or(Path::new("/"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_is_the_file_name_without_the_extension() {
        for (path, name) in [
            ("/boards/Work.json", "Work"),
            ("/boards/v1.2 plan.json", "v1.2 plan"),
            ("/boards/Work", "Work"),
        ] {
            assert_eq!(Project::at(path).name(), name);
        }
        assert_eq!(
            Project::at("/boards/Work.json").folder(),
            std::path::absolute("/boards").unwrap()
        );
    }

    #[test]
    fn a_typed_name_gets_the_extension_it_lacks() {
        for (typed, path) in [
            ("/boards/Work", "/boards/Work.json"),
            ("/boards/v1.2", "/boards/v1.2.json"),
            ("/boards/Work.json", "/boards/Work.json"),
        ] {
            assert_eq!(Project::named(typed), Project::at(path));
        }
    }
}
