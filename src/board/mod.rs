//! The headless core of the board. Nothing here knows about a window.

mod app_files;
mod card;
mod file;
mod filter;
mod history;
mod logic;
mod model;
mod project;
mod recent;

pub use app_files::AppFiles;
pub use card::{Card, CardId, Priority, parse_due_date};
pub use file::{BoardFile, DamageReport, Loaded};
pub use filter::{CardFilter, PriorityFilter};
pub use history::UndoHistory;
pub use logic::{BoardLogic, CardDraft, ProjectFailure, Refusal, SaveFailure};
pub use model::{Board, Column};
pub use project::Project;
pub use recent::RecentProjects;
