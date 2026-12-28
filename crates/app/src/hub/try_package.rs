mod error;

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_flake::{Nix, Target};
use drakeflake_render::shell_quote;
use error::TryError;
pub use error::{BuildError, ToolError};

use super::argv::arg;
use super::listing::{list, readable};
use super::{Hub, HubError, find_program, terminal};

const EXEC_SHELL: &str = "exec \"${SHELL:-sh}\"";

#[derive(Debug, PartialEq, Eq)]
enum Launch {
    App {
        name: String,
        command: Vec<OsString>,
        terminal: bool,
    },
    Shell {
        bins: Vec<PathBuf>,
    },
    Nothing,
}

pub fn try_package(owner: &Arc<Hub>, attr: String) -> Result<(), HubError> {
    if !is_attr_path(&attr) {
        return Err(HubError::invalid(format!(
            "\"{attr}\" is not a package attribute"
        )));
    }

    let target = owner.target().ok_or(HubError::NoTarget)?;
    target
        .config_ref()
        .map_err(|error| HubError::Library(Box::new(error)))?;

    owner.spawn_background("try", move |hub, nix| {
        let built = {
            let _activity = hub
                .console()
                .activity("try", format!("Fetching {attr} to try it…"));

            build_for_trying(nix, &target, &attr)
        };

        let outcome = built
            .map_err(|source| TryError::Build {
                attr: attr.clone(),
                source,
            })
            .and_then(|paths| start(&attr, &launch_for(&paths)));

        match outcome {
            Ok(message) => hub.log(message),
            Err(error) => hub.log_error(error.to_string()),
        }
    });

    Ok(())
}

fn build_for_trying(nix: &Nix, target: &Target, attr: &str) -> Result<Vec<PathBuf>, BuildError> {
    let root = drakeflake_fs::cache_dir().map_err(BuildError::NoCache)?;

    build_linked(nix, target, attr, &root.join("try"))
}

/// The program `name` from `PATH`, or built from the package of that name.
pub(super) fn find_or_build(
    nix: &Nix,
    target: Option<&Target>,
    name: &'static str,
) -> Result<PathBuf, ToolError> {
    if let Some(found) = find_program(name) {
        return Ok(found);
    }

    build_tool(nix, target.ok_or(ToolError::NoTarget(name))?, name)
        .map_err(|source| ToolError::Build { name, source })?
        .into_iter()
        .map(|path| path.join("bin").join(name))
        .find(|path| path.is_file())
        .ok_or(ToolError::NoProgram(name))
}

pub(super) fn build_tool(
    nix: &Nix,
    target: &Target,
    attr: &str,
) -> Result<Vec<PathBuf>, BuildError> {
    if !is_attr_path(attr) {
        return Err(BuildError::NotAttribute(attr.to_owned()));
    }

    let root = drakeflake_fs::cache_dir().map_err(BuildError::NoCache)?;

    build_linked(nix, target, attr, &root.join("tools"))
}

fn build_linked(
    nix: &Nix,
    target: &Target,
    attr: &str,
    dir: &Path,
) -> Result<Vec<PathBuf>, BuildError> {
    let installable = target
        .installable(&format!(".pkgs.{attr}"))
        .map_err(BuildError::Installable)?;

    std::fs::create_dir_all(dir).map_err(|source| BuildError::LinkDir {
        dir: dir.to_path_buf(),
        source,
    })?;
    let link = dir.join(attr);
    log::debug!("building {installable} linked at {}", link.display());

    let output = target
        .run_nix(
            nix,
            [
                arg("build"),
                arg(&installable),
                arg("--out-link"),
                arg(&link),
                arg("--print-out-paths"),
            ],
            drakeflake_exec::LONG_TIMEOUT,
        )
        .map_err(BuildError::Build)?;

    let paths: Vec<PathBuf> = output
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(PathBuf::from)
        .collect();

    log::debug!("built {attr}: {paths:?}");
    Ok(paths)
}

fn launch_for(paths: &[PathBuf]) -> Launch {
    let desktop = paths.iter().find_map(|path| {
        let dir = path.join("share/applications");

        readable(list(&dir)?, &dir)
            .map(|entry| entry.path())
            .filter(|file| file.extension().is_some_and(|ext| ext == "desktop"))
            .filter_map(|file| {
                std::fs::read_to_string(&file)
                    .inspect_err(|err| log::warn!("cannot read {}: {err}", file.display()))
                    .ok()
            })
            .find_map(|text| parse_desktop_entry(&text, path))
    });

    if let Some(app) = desktop {
        log::debug!("launch: {app:?}");
        return app;
    }

    let bins: Vec<PathBuf> = paths
        .iter()
        .map(|path| path.join("bin"))
        .filter(|bin| bin.is_dir())
        .collect();

    let launch = if bins.is_empty() {
        Launch::Nothing
    } else {
        Launch::Shell { bins }
    };

    log::debug!("launch: {launch:?}");
    launch
}

fn parse_desktop_entry(text: &str, package: &Path) -> Option<Launch> {
    let mut in_entry = false;
    let (mut name, mut exec, mut terminal, mut hidden) = (None, None, false, false);

    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            in_entry = line == "[Desktop Entry]";
            continue;
        }

        let Some((key, value)) = line.split_once('=').filter(|_| in_entry) else {
            continue;
        };

        match key.trim() {
            "Name" => name = Some(value.trim().to_owned()),
            "Exec" => exec = Some(value.trim().to_owned()),
            "Terminal" => terminal = value.trim() == "true",
            "NoDisplay" | "Hidden" => hidden |= value.trim() == "true",
            _ => {}
        }
    }

    let mut command: Vec<OsString> = exec_words(&exec?).into_iter().map(OsString::from).collect();

    let program = command.first_mut()?;
    let local = package.join("bin").join(&*program);

    if !Path::new(&*program).is_absolute() && local.is_file() {
        *program = local.into_os_string();
    }

    let name = name.unwrap_or_else(|| program.to_string_lossy().into_owned());

    (!hidden).then_some(Launch::App {
        name,
        command,
        terminal,
    })
}

/// The Desktop Entry rules: double quotes group words, a backslash inside them takes the next
/// character as is, `%%` is a percent sign and the field codes for files and URLs are dropped.
fn exec_words(exec: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word: Option<String> = None;
    let mut quoted = false;
    let mut chars = exec.chars();

    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                quoted = !quoted;
                word.get_or_insert_default();
            }
            '\\' if quoted => word.get_or_insert_default().extend(chars.next()),
            '%' if !quoted => {
                if chars.next() == Some('%') {
                    word.get_or_insert_default().push('%');
                }
            }
            _ if ch.is_whitespace() && !quoted => words.extend(word.take()),
            _ => word.get_or_insert_default().push(ch),
        }
    }

    words.extend(word);
    words
}

fn start(attr: &str, launch: &Launch) -> Result<String, TryError> {
    match launch {
        Launch::App {
            name,
            command,
            terminal: false,
        } => terminal::spawn_detached(command)
            .map(|()| format!("Started {name} from {attr} (not installed)."))
            .map_err(|source| TryError::Start {
                name: name.clone(),
                source,
            }),
        Launch::App {
            command,
            name: _,
            terminal: _,
        } => report(
            attr,
            terminal::open(&terminal::wait_after(&terminal::command_line(command))),
        ),
        Launch::Shell { bins } => report(attr, terminal::open(&shell_script(attr, bins))),
        Launch::Nothing => Ok(format!(
            "{attr} has no programs to run (it is a library or data package)."
        )),
    }
}

fn report(attr: &str, opened: Result<(), terminal::LaunchError>) -> Result<String, TryError> {
    opened
        .map(|()| format!("Opened a terminal to try {attr} (not installed)."))
        .map_err(|source| TryError::Terminal {
            attr: attr.to_owned(),
            source,
        })
}

fn shell_script(attr: &str, bins: &[PathBuf]) -> String {
    let path: Vec<String> = bins
        .iter()
        .map(|bin| bin.to_string_lossy().into_owned())
        .collect();

    let listed: Vec<String> = path.iter().map(|bin| shell_quote(bin)).collect();

    format!(
        "export PATH={}:\"$PATH\"; echo {}; ls {}; echo; {EXEC_SHELL}",
        shell_quote(&path.join(":")),
        shell_quote(&format!(
            "{attr} is available in this shell, not installed. Its programs:"
        )),
        listed.join(" ")
    )
}

fn is_attr_path(attr: &str) -> bool {
    !attr.is_empty()
        && attr.split('.').all(|part| {
            !part.is_empty()
                && !part.starts_with('-')
                && part
                    .chars()
                    .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '\''))
        })
}

#[cfg(test)]
mod tests;
