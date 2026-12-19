//! The choice of the theme and its appearance, and the file that keeps it for the next run.

use std::fs;
use std::io;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::theme::Theme;
use super::themes::{
    AMIGA_WORKBENCH_1, BE_OS, CDE, GNOME_BLUECURVE, IRIX, KDE_2, MAC_PLATINUM, MAC_SYSTEM_1,
    NEXTSTEP, OS2_PM, OS2_WARP, QNX_PHOTON, RHAPSODY, SYSTEM_7, WINDOWS_3, WINDOWS_2000,
    WINDOWS_LONGHORN, WINDOWS_XP,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    QnxPhoton,
    Irix,
    Cde,
    NextStep,
    Os2Warp,
    Windows3,
    WindowsLonghorn,
    Rhapsody,
    System7,
    BeOs,
    MacSystem1,
    Windows2000,
    MacPlatinum,
    AmigaWorkbench1,
    Kde2,
    GnomeBluecurve,
    WindowsXp,
    Os2Pm,
}

impl ThemeMode {
    pub const ALL: [Self; 18] = [
        Self::QnxPhoton,
        Self::Irix,
        Self::Cde,
        Self::NextStep,
        Self::Os2Warp,
        Self::Windows3,
        Self::WindowsLonghorn,
        Self::Rhapsody,
        Self::System7,
        Self::BeOs,
        Self::MacSystem1,
        Self::Windows2000,
        Self::MacPlatinum,
        Self::AmigaWorkbench1,
        Self::Kde2,
        Self::GnomeBluecurve,
        Self::WindowsXp,
        Self::Os2Pm,
    ];

    pub fn name(self) -> &'static str {
        self.theme(Appearance::Light).name
    }

    pub(super) fn theme(self, appearance: Appearance) -> &'static Theme {
        let appearances = match self {
            Self::QnxPhoton => &QNX_PHOTON,
            Self::Irix => &IRIX,
            Self::Cde => &CDE,
            Self::NextStep => &NEXTSTEP,
            Self::Os2Warp => &OS2_WARP,
            Self::Windows3 => &WINDOWS_3,
            Self::WindowsLonghorn => &WINDOWS_LONGHORN,
            Self::Rhapsody => &RHAPSODY,
            Self::System7 => &SYSTEM_7,
            Self::BeOs => &BE_OS,
            Self::MacSystem1 => &MAC_SYSTEM_1,
            Self::Windows2000 => &WINDOWS_2000,
            Self::MacPlatinum => &MAC_PLATINUM,
            Self::AmigaWorkbench1 => &AMIGA_WORKBENCH_1,
            Self::Kde2 => &KDE_2,
            Self::GnomeBluecurve => &GNOME_BLUECURVE,
            Self::WindowsXp => &WINDOWS_XP,
            Self::Os2Pm => &OS2_PM,
        };
        match appearance {
            Appearance::Light => &appearances.light,
            Appearance::Dark => &appearances.dark,
        }
    }
}

/// Which of its two palettes a theme is shown in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Appearance {
    #[default]
    Light,
    Dark,
}

impl Appearance {
    pub const ALL: [Self; 2] = [Self::Light, Self::Dark];

    pub fn name(self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }
}

/// What the user chose, as the file holds it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeChoice {
    pub theme: ThemeMode,
    /// Files from before there were appearances do not have it.
    #[serde(default)]
    pub appearance: Appearance,
}

/// The file that keeps the chosen theme and appearance.
#[derive(Clone, Debug)]
pub struct ThemeFile {
    path: PathBuf,
}

impl ThemeFile {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// The stored choice, or the default one when there is none that can be read.
    pub fn load(&self) -> ThemeChoice {
        let content = fs::read(&self.path).ok();
        content
            .and_then(|content| serde_json::from_slice(&content).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, choice: ThemeChoice) -> io::Result<()> {
        if let Some(directory) = self.path.parent() {
            fs::create_dir_all(directory)?;
        }
        let mut content = serde_json::to_vec_pretty(&choice)?;
        content.push(b'\n');
        fs::write(&self.path, content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file() -> (tempfile::TempDir, ThemeFile) {
        let directory = tempfile::tempdir().unwrap();
        let file = ThemeFile::new(directory.path().join("data/theme.json"));
        (directory, file)
    }

    fn stored(directory: &tempfile::TempDir, file: &ThemeFile, content: &str) -> ThemeChoice {
        fs::create_dir_all(directory.path().join("data")).unwrap();
        fs::write(&file.path, content).unwrap();
        file.load()
    }

    const DEFAULT: ThemeChoice = ThemeChoice {
        theme: ThemeMode::QnxPhoton,
        appearance: Appearance::Light,
    };

    #[test]
    fn a_missing_file_gives_the_default_theme_in_the_light_appearance() {
        let (_directory, file) = file();
        assert_eq!(file.load(), DEFAULT);
    }

    #[test]
    fn each_stored_value_gives_its_theme_and_appearance() {
        let (directory, file) = file();
        for (value, theme) in [
            ("qnxphoton", ThemeMode::QnxPhoton),
            ("irix", ThemeMode::Irix),
            ("cde", ThemeMode::Cde),
            ("nextstep", ThemeMode::NextStep),
            ("os2warp", ThemeMode::Os2Warp),
            ("windows3", ThemeMode::Windows3),
            ("windowslonghorn", ThemeMode::WindowsLonghorn),
            ("rhapsody", ThemeMode::Rhapsody),
            ("system7", ThemeMode::System7),
            ("beos", ThemeMode::BeOs),
            ("macsystem1", ThemeMode::MacSystem1),
            ("windows2000", ThemeMode::Windows2000),
            ("macplatinum", ThemeMode::MacPlatinum),
            ("amigaworkbench1", ThemeMode::AmigaWorkbench1),
            ("kde2", ThemeMode::Kde2),
            ("gnomebluecurve", ThemeMode::GnomeBluecurve),
            ("windowsxp", ThemeMode::WindowsXp),
            ("os2pm", ThemeMode::Os2Pm),
        ] {
            // A file that holds only a theme is from before there were appearances.
            for (more, appearance) in [
                ("", Appearance::Light),
                (r#", "appearance": "light""#, Appearance::Light),
                (r#", "appearance": "dark""#, Appearance::Dark),
            ] {
                let content = format!(r#"{{"theme": "{value}"{more}}}"#);
                let choice = stored(&directory, &file, &content);
                assert_eq!(choice, ThemeChoice { theme, appearance });
            }
        }
    }

    #[test]
    fn unknown_and_unreadable_content_gives_the_default_choice() {
        let (directory, file) = file();
        for content in [
            r#"{"theme": "motif", "appearance": "dark"}"#,
            r#"{"theme": "cde", "appearance": "dim"}"#,
            r#"{"theme": "cde", "appearance": 1}"#,
            r#"{"appearance": "dark"}"#,
            r#"{"theme": 2}"#,
            "{}",
            "cde",
            "",
        ] {
            assert_eq!(stored(&directory, &file, content), DEFAULT, "{content}");
        }
        fs::remove_file(&file.path).unwrap();
        fs::create_dir(&file.path).unwrap();
        assert_eq!(file.load(), DEFAULT);
    }

    #[test]
    fn a_saved_choice_is_loaded_again() {
        let (_directory, file) = file();
        for theme in ThemeMode::ALL {
            for appearance in Appearance::ALL {
                let choice = ThemeChoice { theme, appearance };
                file.save(choice).unwrap();
                assert_eq!(file.load(), choice);
            }
        }
        let content = fs::read_to_string(&file.path).unwrap();
        let value: serde_json::Value = serde_json::from_str(&content).unwrap();
        let expected = serde_json::json!({"theme": "os2pm", "appearance": "dark"});
        assert_eq!(value, expected);
    }
}
