#[cfg(test)]
mod tests;

use core::fmt;
use std::path::{Path, PathBuf};

use drakeflake_config::{Interval, OutOfRange, Tray};

use super::SettingsModel;

const PROGRAM: &str = if cfg!(target_os = "macos") {
    "drakeflake-tray-macos"
} else {
    "drakeflake-tray"
};

const DESKTOP_ENTRY: &str = "[Desktop Entry]\nType=Application\nName=DrakeFlake (tray)\nComment=Checks your system flake for updates\nExec=drakeflake-tray\nIcon=drakeflake\nX-KDE-autostart-after=panel\n";

/// A login shell finds the tray on `PATH`, so package updates (new store paths) need no new agent.
const LAUNCH_AGENT: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>org.dr460nf1r3.drakeflake.tray</string>
  <key>ProgramArguments</key>
  <array>
    <string>/bin/sh</string>
    <string>-lc</string>
    <string>exec drakeflake-tray-macos</string>
  </array>
  <key>RunAtLoad</key><true/>
  <key>ProcessType</key><string>Interactive</string>
</dict>
</plist>
"#;

#[derive(Debug)]
pub enum TrayError {
    Start(crate::hub::terminal::LaunchError),
    Autostart {
        file: PathBuf,
        error: std::io::Error,
    },
}

impl fmt::Display for TrayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Start(error) => write!(f, "Could not start the tray: {error}"),
            Self::Autostart { file, error } => {
                write!(f, "Cannot change {}: {error}", file.display())
            }
        }
    }
}

impl core::error::Error for TrayError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Start(error) => Some(error),
            Self::Autostart { error, file: _ } => Some(error),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Autostart {
    On,
    Off,
}

impl From<bool> for Autostart {
    fn from(on: bool) -> Self {
        if on { Self::On } else { Self::Off }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum TrayEdit {
    Refused(OutOfRange),
    Unchanged,
    Changed(Tray),
}

impl SettingsModel {
    pub(super) fn edit_tray_settings(
        &self,
        edit: impl FnOnce(&mut Tray) -> Result<(), OutOfRange>,
    ) -> Result<(), OutOfRange> {
        let current = self.config.read(|config| config.tray);

        match edit_tray(current, edit) {
            TrayEdit::Changed(tray) => {
                self.config.update(|config| config.tray = tray);
                Ok(())
            }
            TrayEdit::Unchanged => Ok(()),
            TrayEdit::Refused(error) => Err(error),
        }
    }

    /// The error is the text QML shows next to the field.
    pub(super) fn set_named_interval(&self, name: &str, value: i32) -> Result<(), String> {
        let Ok(interval) = name.parse::<Interval>() else {
            return Err(format!("{name} is not a tray interval"));
        };

        let Ok(count) = u32::try_from(value) else {
            return Err(format!("{value} is not allowed for {name}"));
        };

        self.edit_tray_settings(|tray| tray.set_interval(interval, count))
            .map_err(|error| error.to_string())
    }
}

pub fn autostart_file() -> Option<PathBuf> {
    autostart_file_in(drakeflake_fs::home_dir(), drakeflake_fs::config_home())
}

fn autostart_file_in(home: Option<PathBuf>, config_home: Option<PathBuf>) -> Option<PathBuf> {
    if cfg!(target_os = "macos") {
        return home
            .map(|home| home.join("Library/LaunchAgents/org.dr460nf1r3.drakeflake.tray.plist"));
    }

    Some(config_home?.join("autostart/drakeflake-tray.desktop"))
}

pub fn start() -> Result<(), TrayError> {
    let program = std::env::current_exe()
        .ok()
        .and_then(|exe| {
            let dir = exe.parent()?;
            [dir.join(PROGRAM), dir.join("../bin").join(PROGRAM)]
                .into_iter()
                .find(|path| path.is_file())
        })
        .unwrap_or_else(|| PathBuf::from(PROGRAM));

    log::info!("starting the tray: {}", program.display());

    crate::hub::terminal::spawn_detached(&[program.into_os_string()]).map_err(TrayError::Start)
}

pub fn start_at_launch(report: impl FnOnce(TrayError)) {
    let autostart = autostart_file().is_some_and(|file| file.is_file());

    if autostart
        && !drakeflake_config::tray_running()
        && let Err(error) = start()
    {
        report(error);
    }
}

pub fn set_autostart(file: &Path, autostart: Autostart) -> Result<(), TrayError> {
    let entry = if cfg!(target_os = "macos") {
        LAUNCH_AGENT
    } else {
        DESKTOP_ENTRY
    };

    let result = match autostart {
        Autostart::On => file
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(file, entry)),
        Autostart::Off => match std::fs::remove_file(file) {
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
            other => other,
        },
    };

    result.map_err(|error| TrayError::Autostart {
        file: file.to_path_buf(),
        error,
    })?;
    log::info!("tray autostart {autostart:?}");
    Ok(())
}

fn edit_tray(current: Tray, edit: impl FnOnce(&mut Tray) -> Result<(), OutOfRange>) -> TrayEdit {
    let mut next = current;

    if let Err(error) = edit(&mut next) {
        TrayEdit::Refused(error)
    } else if next == current {
        TrayEdit::Unchanged
    } else {
        TrayEdit::Changed(next)
    }
}
