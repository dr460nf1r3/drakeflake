use core::fmt;
use core::time::Duration;
use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_exec::Context;
use drakeflake_flake::{source_file, source_prefix};
use drakeflake_render::OptionName;
use drakeflake_store::ValueSnapshot;
use serde::Serialize;

use super::argv::arg;
use super::programs::NIX_STORE;
use super::reload::HOME_PREFIX;
use super::{Hub, find_program, terminal};

const MIME_QUERY_TIMEOUT: Duration = Duration::from_secs(2);
const FLAKE_FILE: &str = "flake.nix";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Location {
    #[serde(serialize_with = "super::qml_path::lossy")]
    pub file: PathBuf,
    pub line: usize,
    pub display: String,
    pub local: bool,
}

#[derive(Debug)]
pub enum OpenError {
    NotAbsolute(String),
    NotNix(String),
    Symlink(String),
    Launch {
        file: PathBuf,
        source: terminal::LaunchError,
    },
}

impl fmt::Display for OpenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAbsolute(file) => write!(f, "Could not open {file}: not an absolute path"),
            Self::NotNix(file) => write!(f, "Could not open {file}: only .nix files are opened"),
            Self::Symlink(file) => write!(f, "Could not open {file}: it is a symlink"),
            Self::Launch { file, source } => {
                write!(f, "Could not open {}: {source}", file.display())
            }
        }
    }
}

impl core::error::Error for OpenError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Launch { source, file: _ } => Some(source),
            Self::NotAbsolute(_) | Self::NotNix(_) | Self::Symlink(_) => None,
        }
    }
}

#[must_use = "only looks the option up, nothing is opened"]
pub(super) fn locate(
    option: &OptionName,
    files: &[String],
    flake_dir: Option<&Path>,
) -> Vec<Location> {
    files
        .iter()
        .map(|file| {
            let local = flake_dir.and_then(|dir| local_copy(file, dir));
            let is_local = local.is_some();

            let local_display = local.as_deref().zip(flake_dir).map(|(local, dir)| {
                local.strip_prefix(dir).map_or_else(
                    |_| local.to_string_lossy().into_owned(),
                    |relative| relative.to_string_lossy().into_owned(),
                )
            });

            let mut path = local.unwrap_or_else(|| PathBuf::from(file));
            if path.is_dir() {
                path = path.join("default.nix");
            }

            let line = std::fs::read_to_string(&path).map_or_else(
                |err| {
                    log::debug!("cannot read {} to find {option}: {err}", path.display());
                    1
                },
                |text| find_line(&text, option.as_str()),
            );

            let display = local_display.unwrap_or_else(|| path.to_string_lossy().into_owned());

            Location {
                file: path,
                line,
                display,
                local: is_local,
            }
        })
        .collect()
}

/// Reads and parses files, so it runs off the GUI thread.
#[must_use = "only looks the options up, nothing is opened"]
pub(super) fn locate_all(
    snapshot: &ValueSnapshot,
    flake_dir: Option<&Path>,
) -> HashMap<OptionName, Vec<Location>> {
    snapshot
        .user_set()
        .map(|(name, files)| (name.clone(), locate(name, files, flake_dir)))
        .collect()
}

pub(super) fn local_copy(file: &str, flake_dir: &Path) -> Option<PathBuf> {
    let rest = file.strip_prefix(NIX_STORE)?.strip_prefix('/')?;
    let (name, relative) = rest.split_once('/')?;

    own_copy(
        &Path::new(NIX_STORE).join(name),
        Path::new(relative),
        flake_dir,
    )
}

fn own_copy(source: &Path, relative: &Path, flake_dir: &Path) -> Option<PathBuf> {
    let own_flake = flake_dir.join(FLAKE_FILE);

    // `nixosSystem` gives modules written in the user's flake.nix the name of its own flake.nix.
    if relative == Path::new(FLAKE_FILE) && source.join("nixos/lib/eval-config.nix").is_file() {
        return own_flake.is_file().then_some(own_flake);
    }

    let module = |path: PathBuf| {
        if path.is_dir() {
            path.join("default.nix")
        } else {
            path
        }
    };

    let local = module(source_file(flake_dir, relative));
    let stored_flake = source.join(source_prefix(flake_dir)).join(FLAKE_FILE);

    // Another input can have a file of the same path. An older copy of this flake still counts,
    // since values keep their store paths until they are evaluated again.
    let is_own = !source.is_dir()
        || same_content(&stored_flake, &own_flake)
        || same_content(&module(source.join(relative)), &local);

    (local.is_file() && is_own).then_some(local)
}

fn same_content(stored: &Path, local: &Path) -> bool {
    match (std::fs::read(stored), std::fs::read(local)) {
        (Ok(stored), Ok(local)) => stored == local,
        (Err(_), _) | (_, Err(_)) => false,
    }
}

pub(super) fn find_line(text: &str, option: &str) -> usize {
    defined_at(text, option).unwrap_or_else(|| {
        log::debug!("{option}: no literal definition in the file");
        1
    })
}

pub(super) fn defined_at(text: &str, option: &str) -> Option<usize> {
    let relative = option
        .strip_prefix(HOME_PREFIX)
        .and_then(|rest| rest.split_once('.'))
        .map(|(_, inside)| inside);

    core::iter::once(option)
        .chain(relative)
        .find_map(|name| {
            drakeflake_validate::definition_sites(text, &OptionName::from(name))
                .first()
                .copied()
        })
        .map(|site| site.line)
}

fn clamp_line(line: i32) -> usize {
    usize::try_from(line).unwrap_or(1).max(1)
}

pub fn open_and_report(hub: &Arc<Hub>, file: String, line: i32) {
    hub.spawn_background("editor", move |hub, nix| {
        report(hub, open_in_editor(nix.context(), &file, clamp_line(line)));
    });
}

pub fn open_own_and_report(hub: &Arc<Hub>, file: PathBuf) {
    hub.spawn_background("editor", move |hub, nix| {
        report(hub, open_at(nix.context(), &file, 1));
    });
}

fn report(hub: &Hub, opened: Result<String, OpenError>) {
    match opened {
        Ok(done) => hub.log(done),
        Err(error) => hub.log_error(error.to_string()),
    }
}

pub(super) fn open_in_editor(exec: &Context, file: &str, line: usize) -> Result<String, OpenError> {
    let path = Path::new(file);

    if !path.is_absolute() {
        return Err(OpenError::NotAbsolute(file.to_owned()));
    }

    if path.extension().is_none_or(|ext| ext != "nix") {
        return Err(OpenError::NotNix(file.to_owned()));
    }

    if let Ok(meta) = std::fs::symlink_metadata(path)
        && meta.file_type().is_symlink()
    {
        return Err(OpenError::Symlink(file.to_owned()));
    }

    open_at(exec, path, line)
}

fn open_at(exec: &Context, file: &Path, line: usize) -> Result<String, OpenError> {
    let opened = gui_editor_command(exec, file, line)
        .or_else(|| mac_editor_command(file, line))
        .map_or_else(
            || open_with_default_app(file),
            |command| terminal::spawn_detached(&command),
        );

    opened
        .map(|()| format!("Opened {} at line {line}.", file.display()))
        .map_err(|source| OpenError::Launch {
            file: file.to_path_buf(),
            source,
        })
}

fn at_line(file: &Path, line: usize) -> OsString {
    let mut text = file.as_os_str().to_owned();
    text.push(format!(":{line}"));
    text
}

fn mac_editor_command(file: &Path, line: usize) -> Option<Vec<OsString>> {
    let crate::macos::TextApp { path: app, bundle } = crate::macos::default_text_app()?;
    log::debug!("default text editor: {bundle} at {}", app.display());

    Some(mac_editor_arguments(&app, &bundle, file, line))
}

fn mac_editor_arguments(app: &Path, bundle: &str, file: &Path, line: usize) -> Vec<OsString> {
    let bundle = bundle.to_ascii_lowercase();
    let position = at_line(file, line);
    let tool = if bundle.starts_with("dev.zed.zed") {
        Some(("Contents/MacOS/cli", vec![position]))
    } else if bundle == "com.microsoft.vscode" {
        Some(("Contents/Resources/app/bin/code", vec![arg("-g"), position]))
    } else if bundle == "com.vscodium" {
        Some((
            "Contents/Resources/app/bin/codium",
            vec![arg("-g"), position],
        ))
    } else if bundle.starts_with("com.sublimetext.") {
        Some(("Contents/SharedSupport/bin/subl", vec![position]))
    } else {
        None
    };

    if let Some((relative, args)) = tool {
        let program = app.join(relative);

        if program.is_file() {
            let mut command = vec![arg(&program)];
            command.extend(args);
            return command;
        }

        log::debug!(
            "{} is missing, opening the app without a line",
            program.display()
        );
    }

    vec![arg("open"), arg("-a"), arg(app), arg(file)]
}

fn open_with_default_app(file: &Path) -> Result<(), terminal::LaunchError> {
    let mut command = vec![arg(terminal::OPENER)];

    if cfg!(target_os = "macos") {
        command.push(arg("-t"));
    }

    command.push(arg(file));
    terminal::spawn_detached(&command)
}

fn gui_editor_command(exec: &Context, file: &Path, line: usize) -> Option<Vec<OsString>> {
    let output = exec
        .command(
            "xdg-mime",
            ["query", "default", "text/plain"],
            MIME_QUERY_TIMEOUT,
        )
        .inspect_err(|err| log::debug!("xdg-mime failed: {err}"))
        .ok()?;

    let desktop = output.stdout().to_ascii_lowercase();
    log::debug!("default text editor: {}", desktop.trim());

    let (program, args) = editor_arguments(&desktop, file, line)?;
    let Some(path) = find_program(program) else {
        log::debug!("{program} is the default editor but not in PATH");
        return None;
    };

    let mut command = vec![arg(&path)];
    command.extend(args);
    Some(command)
}

fn editor_arguments(
    desktop: &str,
    file: &Path,
    line: usize,
) -> Option<(&'static str, Vec<OsString>)> {
    let plus_line = || vec![arg(format!("+{line}")), arg(file)];
    let line_flag = || vec![arg("--line"), arg(line.to_string()), arg(file)];

    Some(if desktop.contains("kate") {
        ("kate", line_flag())
    } else if desktop.contains("kwrite") {
        ("kwrite", line_flag())
    } else if desktop.contains("codium") {
        ("codium", vec![arg("-g"), at_line(file, line)])
    } else if desktop.contains("code") {
        ("code", vec![arg("-g"), at_line(file, line)])
    } else if desktop.contains("zed") {
        ("zeditor", vec![at_line(file, line)])
    } else if desktop.contains("gnome.texteditor") || desktop.contains("gnome-text-editor") {
        ("gnome-text-editor", plus_line())
    } else if desktop.contains("emacs") {
        ("emacs", plus_line())
    } else {
        return None;
    })
}

#[cfg(test)]
mod tests;
