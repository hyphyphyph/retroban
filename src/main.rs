#![cfg_attr(windows, windows_subsystem = "windows")]

use std::process::ExitCode;

use retroban::board::{AppFiles, BoardLogic};
use retroban::interface::{self, DesktopChooser, RetrobanApp, ThemeFile};

fn main() -> ExitCode {
    let Some(files) = AppFiles::locate() else {
        eprintln!("retroban: no home directory, so there is nowhere to keep the board");
        return ExitCode::FAILURE;
    };
    let theme = ThemeFile::new(files.theme());
    let logic = BoardLogic::start(&files);
    let result = eframe::run_native(
        interface::WINDOW_TITLE,
        interface::native_options(),
        Box::new(|cc| {
            Ok(Box::new(RetrobanApp::new(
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
            eprintln!("retroban: the window could not be opened: {error}");
            ExitCode::FAILURE
        }
    }
}
