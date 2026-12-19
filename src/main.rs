#![cfg_attr(windows, windows_subsystem = "windows")]

use std::process::ExitCode;

use kanban_board::board::{AppFiles, BoardLogic};
use kanban_board::interface::{self, DesktopChooser, KanbanApp, ThemeFile};

fn main() -> ExitCode {
    let Some(files) = AppFiles::locate() else {
        eprintln!("kanban-board: no home directory, so there is nowhere to keep the board");
        return ExitCode::FAILURE;
    };
    let theme = ThemeFile::new(files.theme());
    let logic = BoardLogic::start(&files);
    let result = eframe::run_native(
        interface::WINDOW_TITLE,
        interface::native_options(),
        Box::new(|cc| {
            Ok(Box::new(KanbanApp::new(
                &cc.egui_ctx,
                logic,
                theme,
                Box::new(DesktopChooser),
            )))
        }),
    );
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("kanban-board: the window could not be opened: {error}");
            ExitCode::FAILURE
        }
    }
}
