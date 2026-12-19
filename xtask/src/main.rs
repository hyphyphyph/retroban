//! The tasks of the project that cargo has no command for. Run `cargo xtask help`.

mod install;

use std::path::PathBuf;
use std::process::ExitCode;

use install::Place;

const USAGE: &str = "\
Usage: cargo xtask <task>

  install [--prefix DIR] [--no-build]
      Build Kanban Board and install it, with its icon and its entry in the
      applications menu, for the current user below ~/.local.
      --prefix DIR  Install below DIR instead
      --no-build    Install the release build that is already there

  uninstall [--prefix DIR]
      Remove what install put there. Boards and settings stay.

For every user of the computer:
  cargo build --release --workspace --locked
  sudo target/release/xtask install --no-build --prefix /usr/local
";

#[derive(Debug, PartialEq)]
enum Task {
    Help,
    Install {
        prefix: Option<PathBuf>,
        build: bool,
    },
    Uninstall {
        prefix: Option<PathBuf>,
    },
}

/// Reads the arguments, or says what is wrong with them.
fn parse(arguments: impl IntoIterator<Item = String>) -> Result<Task, String> {
    let mut arguments = arguments.into_iter();
    let task = arguments.next().ok_or("a task is missing")?;
    let installs = match task.as_str() {
        "install" => true,
        "uninstall" => false,
        "help" | "-h" | "--help" => return Ok(Task::Help),
        _ => return Err(format!("there is no task {task}")),
    };
    let mut prefix = None;
    let mut build = true;
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--prefix" => {
                let directory = arguments.next().filter(|directory| !directory.is_empty());
                prefix = Some(directory.ok_or("--prefix needs a directory")?.into());
            }
            "--no-build" if installs => build = false,
            "-h" | "--help" => return Ok(Task::Help),
            _ => return Err(format!("{task} does not take {argument}")),
        }
    }
    Ok(if installs {
        Task::Install { prefix, build }
    } else {
        Task::Uninstall { prefix }
    })
}

fn main() -> ExitCode {
    let task = match parse(std::env::args().skip(1)) {
        Ok(task) => task,
        Err(problem) => {
            eprintln!("xtask: {problem}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    let done = match task {
        Task::Help => {
            print!("{USAGE}");
            Ok(())
        }
        Task::Install { prefix, build } => {
            Place::find(prefix).and_then(|place| install::install(&place, build))
        }
        Task::Uninstall { prefix } => {
            Place::find(prefix).and_then(|place| install::uninstall(&place))
        }
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("xtask: {problem}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(line: &str) -> Result<Task, String> {
        parse(line.split_whitespace().map(String::from))
    }

    #[test]
    fn tasks_and_their_options_are_read() {
        assert_eq!(
            read("install"),
            Ok(Task::Install {
                prefix: None,
                build: true
            })
        );
        assert_eq!(
            read("install --no-build --prefix /usr/local"),
            Ok(Task::Install {
                prefix: Some("/usr/local".into()),
                build: false
            })
        );
        assert_eq!(read("uninstall"), Ok(Task::Uninstall { prefix: None }));
        assert_eq!(read("uninstall --help"), Ok(Task::Help));
    }

    #[test]
    fn wrong_arguments_are_refused() {
        for line in [
            "",
            "instal",
            "install --prefix",
            "install now",
            "uninstall --no-build",
        ] {
            assert!(read(line).is_err(), "{line}");
        }
    }
}
