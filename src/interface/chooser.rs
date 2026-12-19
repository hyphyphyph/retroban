//! The file chooser of the desktop.

use std::path::PathBuf;

use eframe::Frame;
use rfd::FileDialog;

/// What the user is to choose a file for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// An existing project.
    Open,
    /// The place and name of a new project.
    Create,
}

#[derive(Clone, Debug)]
pub struct ChooserRequest {
    pub purpose: Purpose,
    /// Where the chooser starts.
    pub folder: PathBuf,
    /// The name it suggests for a new project.
    pub name: String,
}

/// Takes the chosen file, or `None` when the user cancelled.
pub type Chosen = Box<dyn FnOnce(Option<PathBuf>) + Send>;

pub trait FileChooser {
    /// Asks the user for a file without waiting for the answer.
    fn choose(&self, request: ChooserRequest, frame: &Frame, chosen: Chosen);
}

/// The chooser that the desktop shows for every application.
pub struct DesktopChooser;

impl FileChooser for DesktopChooser {
    fn choose(&self, request: ChooserRequest, frame: &Frame, chosen: Chosen) {
        let dialog = FileDialog::new()
            .set_parent(frame)
            .set_directory(&request.folder)
            .add_filter("Retroban projects", &["json"]);
        // The window keeps working while the chooser is open.
        std::thread::spawn(move || {
            chosen(match request.purpose {
                Purpose::Open => dialog.set_title("Open project").pick_file(),
                Purpose::Create => dialog
                    .set_title("New project")
                    .set_file_name(request.name)
                    .save_file(),
            });
        });
    }
}
