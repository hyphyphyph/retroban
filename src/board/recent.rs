use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::Project;

const MOST: usize = 8;

/// The projects that the application remembers, and the file that keeps them.
#[derive(Clone, Debug)]
pub struct RecentProjects {
    record: PathBuf,
    last: Option<Project>,
    /// Most recent first, each path once.
    list: Vec<Project>,
}

#[derive(Default, Serialize, Deserialize)]
struct Record {
    last: Option<String>,
    recent: Vec<String>,
}

impl RecentProjects {
    /// Reads the record. One that is missing or malformed remembers nothing.
    pub fn load(record: impl Into<PathBuf>) -> Self {
        let record = record.into();
        let content = fs::read(&record).ok();
        let stored: Record = content
            .and_then(|content| serde_json::from_slice(&content).ok())
            .unwrap_or_default();
        let mut list: Vec<Project> = Vec::new();
        for project in stored.recent.into_iter().map(Project::at) {
            if list.len() < MOST && !list.contains(&project) {
                list.push(project);
            }
        }
        Self {
            record,
            last: stored.last.map(Project::at),
            list,
        }
    }

    /// The project that was open last.
    pub fn last(&self) -> Option<&Project> {
        self.last.as_ref()
    }

    pub fn list(&self) -> &[Project] {
        &self.list
    }

    /// Forgets the projects whose files no longer exist.
    pub fn drop_missing(&mut self) {
        self.list.retain(|project| project.path().exists());
        self.last = self.last.take().filter(|last| last.path().exists());
    }

    /// Puts a project at the front, as the last one that was open.
    pub fn opened(&mut self, project: &Project) {
        self.list.retain(|other| other != project);
        self.list.insert(0, project.clone());
        self.list.truncate(MOST);
        self.last = Some(project.clone());
        self.keep();
    }

    pub fn forget(&mut self, path: &Path) {
        self.list.retain(|project| project.path() != path);
        self.keep();
    }

    /// Follows the projects in the directory `from`, which is now at `to`.
    pub(super) fn moved(&mut self, from: &Path, to: &Path) {
        for project in self.list.iter_mut().chain(&mut self.last) {
            if let Ok(rest) = project.path().strip_prefix(from) {
                *project = Project::at(to.join(rest));
            }
        }
        self.keep();
    }

    /// Writes the record. The list still holds for this run when that fails.
    fn keep(&self) {
        let _ = self.save();
    }

    fn save(&self) -> io::Result<()> {
        // JSON has no way to write a path that is not Unicode.
        let text = |project: &Project| project.path().to_str().map(str::to_owned);
        let record = Record {
            last: self.last.as_ref().and_then(text),
            recent: self.list.iter().filter_map(text).collect(),
        };
        if let Some(directory) = self.record.parent() {
            fs::create_dir_all(directory)?;
        }
        let mut content = serde_json::to_vec_pretty(&record)?;
        content.push(b'\n');
        fs::write(&self.record, content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(recent: &RecentProjects) -> Vec<String> {
        recent.list().iter().map(Project::name).collect()
    }

    #[test]
    fn a_record_is_loaded_as_it_was_saved() {
        let directory = tempfile::tempdir().unwrap();
        let record = directory.path().join("data/projects.json");
        let mut recent = RecentProjects::load(&record);
        assert!(recent.last().is_none() && recent.list().is_empty());
        for name in ["a", "b", "c"] {
            recent.opened(&Project::at(format!("/boards/{name}.json")));
        }
        let again = RecentProjects::load(&record);
        assert_eq!(again.last(), recent.last());
        assert_eq!(again.list(), recent.list());

        let content = fs::read(&record).unwrap();
        let value: serde_json::Value = serde_json::from_slice(&content).unwrap();
        // On Windows the absolute path has a drive as well.
        let [a, b, c] = ["a", "b", "c"].map(|name| {
            let path = std::path::absolute(format!("/boards/{name}.json")).unwrap();
            path.to_str().unwrap().to_owned()
        });
        let expected = serde_json::json!({ "last": c, "recent": [c, b, a] });
        assert_eq!(value, expected);
    }

    #[test]
    fn an_opened_project_moves_to_the_front_of_at_most_eight() {
        let directory = tempfile::tempdir().unwrap();
        let mut recent = RecentProjects::load(directory.path().join("projects.json"));
        for n in 0..10 {
            recent.opened(&Project::at(format!("/boards/{n}.json")));
        }
        assert_eq!(names(&recent), ["9", "8", "7", "6", "5", "4", "3", "2"]);
        recent.opened(&Project::at("/boards/5.json"));
        assert_eq!(names(&recent), ["5", "9", "8", "7", "6", "4", "3", "2"]);
        assert_eq!(recent.last().unwrap().name(), "5");
    }

    #[test]
    fn a_record_that_cannot_be_read_remembers_nothing() {
        let directory = tempfile::tempdir().unwrap();
        let record = directory.path().join("projects.json");
        for content in [
            "",
            "{",
            "[]",
            r#"{"last": 1, "recent": []}"#,
            r#"{"last": "/a.json"}"#,
        ] {
            fs::write(&record, content).unwrap();
            let recent = RecentProjects::load(&record);
            assert!(
                recent.last().is_none() && recent.list().is_empty(),
                "{content}"
            );
        }
    }
}
