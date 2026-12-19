//! Installs the program, its icon and its desktop entry, and removes them again.

use std::env;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const NAME: &str = "kanban-board";
/// The sizes in which the icon is there as a picture, beside the drawing.
const SIZES: [u32; 9] = [16, 22, 24, 32, 48, 64, 128, 256, 512];

type Done = Result<(), String>;

/// Where the parts of the application are installed.
pub struct Place {
    prefix: PathBuf,
    share: PathBuf,
}

impl Place {
    /// Below the prefix, or else where the programs of the current user belong.
    pub fn find(prefix: Option<PathBuf>) -> Result<Self, String> {
        if let Some(prefix) = prefix {
            let prefix = std::path::absolute(&prefix).map_err(|e| failed(&prefix, &e))?;
            return Ok(Self::below(prefix));
        }
        let home = env::home_dir().ok_or("there is no home directory; use --prefix")?;
        let mut place = Self::below(home.join(".local"));
        // The XDG specification says that a relative path is to be ignored.
        if let Some(data) = env::var_os("XDG_DATA_HOME").map(PathBuf::from)
            && data.is_absolute()
        {
            place.share = data;
        }
        Ok(place)
    }

    fn below(prefix: PathBuf) -> Self {
        let share = prefix.join("share");
        Self { prefix, share }
    }

    fn program(&self) -> PathBuf {
        self.prefix.join("bin").join(NAME)
    }

    fn entries(&self) -> PathBuf {
        self.share.join("applications")
    }

    fn entry(&self) -> PathBuf {
        self.entries().join(format!("{NAME}.desktop"))
    }

    fn icons(&self) -> PathBuf {
        self.share.join("icons/hicolor")
    }

    /// Each file of the icon in the project, and the place it is installed to.
    fn icon_files(&self) -> Vec<(PathBuf, PathBuf)> {
        let from = project().join("assets/icon");
        let drawing = (
            from.join(format!("{NAME}.svg")),
            self.icons().join(format!("scalable/apps/{NAME}.svg")),
        );
        let pictures = SIZES.map(|size| {
            (
                from.join(format!("{NAME}-{size}.png")),
                self.icons().join(format!("{size}x{size}/apps/{NAME}.png")),
            )
        });
        std::iter::once(drawing).chain(pictures).collect()
    }
}

pub fn install(place: &Place, build: bool) -> Done {
    let target = target()?;
    if build {
        run_build(&target)?;
    }
    let built = target.join("release").join(NAME);
    if !built.is_file() {
        return Err(format!(
            "there is no release build at {}; leave out --no-build to make one",
            built.display()
        ));
    }
    put(place, &built)?;
    refresh(place);
    println!(
        "Installed Kanban Board in {}. It is in the applications menu now.",
        place.prefix.display()
    );
    Ok(())
}

pub fn uninstall(place: &Place) -> Done {
    remove(place)?;
    refresh(place);
    println!(
        "Removed Kanban Board from {}. Boards and settings are still there.",
        place.prefix.display()
    );
    Ok(())
}

fn put(place: &Place, built: &Path) -> Done {
    let bytes = |path: &Path| fs::read(path).map_err(|e| failed(path, &e));
    write(&place.program(), &bytes(built)?, 0o755)?;
    for (from, to) in place.icon_files() {
        write(&to, &bytes(&from)?, 0o644)?;
    }
    let source = project().join(format!("assets/{NAME}.desktop"));
    let text = fs::read_to_string(&source).map_err(|e| failed(&source, &e))?;
    let entry = entry_for(&text, &place.program())?;
    write(&place.entry(), entry.as_bytes(), 0o644)
}

fn remove(place: &Place) -> Done {
    let icons = place.icon_files().into_iter().map(|(_, to)| to);
    for path in [place.program(), place.entry()].into_iter().chain(icons) {
        match fs::remove_file(&path) {
            Err(e) if e.kind() != ErrorKind::NotFound => return Err(failed(&path, &e)),
            _ => {}
        }
    }
    Ok(())
}

/// The directory of the project, which holds the one of this package.
fn project() -> &'static Path {
    let package = Path::new(env!("CARGO_MANIFEST_DIR"));
    package.parent().unwrap_or(package)
}

/// The target directory in use, in which cargo put this program as well.
fn target() -> Result<PathBuf, String> {
    let program = env::current_exe().map_err(|e| format!("cannot find the build: {e}"))?;
    let target = program.ancestors().nth(2);
    Ok(target.ok_or("cannot find the build")?.to_owned())
}

fn run_build(target: &Path) -> Done {
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let status = Command::new(cargo)
        .args(["build", "--release", "--locked", "--package", NAME])
        .arg("--target-dir")
        .arg(target)
        .current_dir(project())
        .status()
        .map_err(|e| format!("cargo could not be started: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err("the build failed, so nothing was installed".into())
    }
}

/// The desktop entry with the full path of the program, because `~/.local/bin` is not on
/// the `PATH` of every desktop.
fn entry_for(text: &str, program: &Path) -> Result<String, String> {
    let path = program
        .to_str()
        .filter(|path| !path.contains(char::is_control))
        .ok_or("the path of the program cannot be written in a desktop entry")?;
    let mut quoted = String::new();
    for c in path.chars() {
        match c {
            // Escaped once for the quotes, and the backslash again for the file.
            '"' | '`' | '$' => quoted.extend(['\\', '\\', c]),
            '\\' => quoted.push_str(r"\\\\"),
            '%' => quoted.push_str("%%"),
            _ => quoted.push(c),
        }
    }
    let lines = text.lines().map(|line| {
        if line.starts_with("Exec=") {
            format!("Exec=\"{quoted}\"\n")
        } else {
            format!("{line}\n")
        }
    });
    Ok(lines.collect())
}

/// Writes a file beside its place and moves it there, so that a copy of the program that
/// is running goes on undisturbed.
fn write(path: &Path, bytes: &[u8], mode: u32) -> Done {
    let mut new = path.as_os_str().to_owned();
    new.push(".new");
    let new = PathBuf::from(new);
    let written = path
        .parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(&new, bytes))
        .and_then(|()| set_mode(&new, mode))
        .and_then(|()| fs::rename(&new, path));
    written.map_err(|e| {
        // There may be nothing to clean up, and the first problem is the one to tell.
        let _ = fs::remove_file(&new);
        failed(path, &e)
    })
}

#[cfg(unix)]
fn set_mode(path: &Path, mode: u32) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(mode))
}

#[cfg(not(unix))]
fn set_mode(_: &Path, _: u32) -> std::io::Result<()> {
    Ok(())
}

/// Tells the desktop about the change. Without these tools it finds out by itself, so a
/// failure here is none of the installation.
fn refresh(place: &Place) {
    let quietly = |command: &mut Command| {
        let _ = command.stdout(Stdio::null()).stderr(Stdio::null()).status();
    };
    quietly(
        Command::new("update-desktop-database")
            .arg("-q")
            .arg(place.entries()),
    );
    let icons = place.icons();
    if icons.join("icon-theme.cache").is_file() {
        quietly(
            Command::new("gtk-update-icon-cache")
                .arg("-qtf")
                .arg(&icons),
        );
    }
    // For desktops that watch only the folder itself.
    if let Ok(folder) = fs::File::open(&icons) {
        let _ = folder.set_modified(std::time::SystemTime::now());
    }
}

fn failed(path: &Path, error: &std::io::Error) -> String {
    format!("{}: {error}", path.display())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    fn files_below(directory: &Path) -> usize {
        let entries = fs::read_dir(directory).unwrap();
        entries
            .map(|entry| entry.unwrap().path())
            .map(|path| if path.is_dir() { files_below(&path) } else { 1 })
            .sum()
    }

    // Desktop entries are for Linux, and a Windows path is escaped in them.
    #[cfg(unix)]
    #[test]
    fn everything_is_installed_updated_and_removed() {
        let directory = tempfile::tempdir().unwrap();
        let place = Place::below(directory.path().join("a place"));
        let built = directory.path().join("built");
        // What the application keeps must outlive it.
        let board = place.share.join(NAME).join("board.json");
        write(&board, b"{}", 0o644).unwrap();

        for version in ["one", "two"] {
            fs::write(&built, version).unwrap();
            put(&place, &built).unwrap();
            assert_eq!(fs::read_to_string(place.program()).unwrap(), version);
        }
        let entry = fs::read_to_string(place.entry()).unwrap();
        let exec = format!("Exec=\"{}\"", place.program().display());
        assert!(entry.lines().any(|line| line == exec), "{entry}");
        assert_eq!(files_below(&place.prefix), 1 + 2 + 1 + SIZES.len());

        remove(&place).unwrap();
        remove(&place).unwrap();
        assert_eq!(files_below(&place.prefix), 1);
        assert!(board.is_file());
    }

    #[cfg(unix)]
    #[test]
    fn the_program_can_be_run() {
        use std::os::unix::fs::PermissionsExt;
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("program");
        write(&path, b"", 0o755).unwrap();
        let mode = fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o755);
    }

    #[test]
    fn special_characters_in_the_path_are_escaped() {
        let entry = entry_for("Name=A\nExec=a\n", Path::new(r"/a b/$5/50%/x\y")).unwrap();
        assert_eq!(entry, "Name=A\nExec=\"/a b/\\\\$5/50%%/x\\\\\\\\y\"\n");
    }
}
