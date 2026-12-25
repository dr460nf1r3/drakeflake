mod error;

use core::time::Duration;
use std::collections::HashSet;
use std::ffi::OsStr;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_exec::Context;
use drakeflake_flake::Nix;
use drakeflake_fs::DirsError;
use error::{DownloadError, LocatorError};

use super::services::Services;
use super::{CommandLookupError, Hub, PackagesMsg, find_program, try_package};

const LOCATE_TIMEOUT: Duration = Duration::from_secs(60);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(600);

const OUTPUTS: &[&str] = &["out", "bin", "lib", "dev", "man", "doc", "info", "debug"];

pub fn find_command(owner: &Arc<Hub>, command: String) {
    owner.spawn_background("find-command", move |hub, nix| {
        let result = locate(hub.services(), nix, &command);
        match &result {
            Ok(found) => log::debug!("command {command}: {} packages", found.len()),
            Err(CommandLookupError::MissingIndex) => {
                log::debug!("command {command}: no nix-index database");
            }
            Err(
                error @ (CommandLookupError::NotAProgramName
                | CommandLookupError::Run(_)
                | CommandLookupError::Failed(_)),
            ) => {
                log::warn!("command {command}: lookup failed: {error}");
            }
        }

        hub.mail.packages.post(PackagesMsg::Commands {
            command,
            result: result.map(|attrs| {
                attrs
                    .into_iter()
                    .map(drakeflake_render::PackageAttr::from)
                    .collect()
            }),
        });
    });
}

fn locate(
    services: Services<'_>,
    nix: &Nix,
    command: &str,
) -> Result<Vec<String>, CommandLookupError> {
    if command.is_empty() || command.contains('/') || command.chars().any(char::is_whitespace) {
        return Err(CommandLookupError::NotAProgramName);
    }

    let database = database_dir().ok_or(CommandLookupError::MissingIndex)?;
    let locate =
        nix_locate(services, nix).map_err(|error| CommandLookupError::Failed(error.to_string()))?;

    log::debug!(
        "looking up {command} with {} in {}",
        locate.display(),
        database.display()
    );
    let pattern = format!("/bin/{command}");
    let args = [
        OsStr::new("--db"),
        database.as_os_str(),
        OsStr::new("--minimal"),
        OsStr::new("--whole-name"),
        OsStr::new("--at-root"),
        OsStr::new(&pattern),
    ];

    let captured = nix.context().command(&locate, args, LOCATE_TIMEOUT)?;
    if !captured.success() {
        return Err(CommandLookupError::Failed(
            captured.stderr().trim().to_owned(),
        ));
    }

    Ok(attributes(captured.stdout()))
}

pub fn commands_ready() -> bool {
    database_dir().is_some() && find_program("nix-locate").is_some()
}

fn nix_locate(services: Services<'_>, nix: &Nix) -> Result<PathBuf, LocatorError> {
    if let Some(path) = find_program("nix-locate") {
        return Ok(path);
    }

    let target = services.session.target().ok_or(LocatorError::NoTarget)?;

    log::debug!("nix-locate not on PATH: building nix-index");
    let built = {
        let _activity = services
            .console
            .activity("find-command", "Getting nix-locate…");

        try_package::build_tool(nix, &target, "nix-index")
    };

    built
        .map_err(LocatorError::Build)?
        .into_iter()
        .map(|path| path.join("bin/nix-locate"))
        .find(|path| path.is_file())
        .ok_or(LocatorError::NoLocate)
}

pub fn download_command_index(owner: &Arc<Hub>) {
    owner.spawn_persistent("command-index", |hub, nix| {
        let result = {
            let _activity = hub
                .console()
                .activity("command-index", "Downloading the command index…");

            own_database_dir()
                .map_err(DownloadError::NoCache)
                .and_then(|dir| download_database(nix.context(), &dir))
                .map_err(|error| format!("Could not download the command index: {error}"))
        };

        match &result {
            Ok(()) => hub.log("Command index downloaded."),
            Err(error) => hub.log_error(error.clone()),
        }

        hub.mail.packages.post(PackagesMsg::CommandIndex(result));
    });
}

fn database_url() -> String {
    let os = match drakeflake_flake::SystemKind::native() {
        drakeflake_flake::SystemKind::NixOs | drakeflake_flake::SystemKind::Home => "linux",
        drakeflake_flake::SystemKind::Darwin => "darwin",
    };

    format!(
        "https://github.com/nix-community/nix-index-database/releases/latest/download/index-{}-{os}",
        std::env::consts::ARCH
    )
}

fn own_database_dir() -> Result<PathBuf, DirsError> {
    Ok(drakeflake_fs::cache_dir()?.join("nix-index"))
}

fn database_dir() -> Option<PathBuf> {
    let home_default =
        std::env::var_os("HOME").map(|home| Path::new(&home).join(".cache/nix-index"));

    let own = own_database_dir()
        .inspect_err(|err| log::warn!("no own nix-index folder: {err}"))
        .ok();

    [own, home_default]
        .into_iter()
        .flatten()
        .find(|dir| dir.join("files").is_file())
}

fn download_database(exec: &Context, dir: &Path) -> Result<(), DownloadError> {
    std::fs::create_dir_all(dir).map_err(|source| DownloadError::CreateDir {
        dir: dir.to_owned(),
        source,
    })?;
    let partial = dir.join("files.part");
    let url = database_url();
    log::debug!("downloading {url} to {}", dir.display());

    let downloaded = exec
        .command(
            "curl",
            [
                OsStr::new("-sSfL"),
                OsStr::new("--proto"),
                OsStr::new("=https"),
                OsStr::new("--proto-redir"),
                OsStr::new("=https"),
                OsStr::new("--retry"),
                OsStr::new("2"),
                OsStr::new("-o"),
                partial.as_os_str(),
                OsStr::new("--"),
                OsStr::new(&url),
            ],
            DOWNLOAD_TIMEOUT,
        )
        .map_err(DownloadError::Run)
        .and_then(|captured| {
            if captured.success() {
                Ok(())
            } else {
                Err(DownloadError::Failed(captured.stderr().trim().to_owned()))
            }
        });

    if downloaded.is_err() {
        if let Err(err) = std::fs::remove_file(&partial)
            && err.kind() != ErrorKind::NotFound
        {
            log::warn!("cannot remove {}: {err}", partial.display());
        }

        return downloaded;
    }

    let database = dir.join("files");
    std::fs::rename(&partial, &database).map_err(DownloadError::Rename)?;
    log::debug!(
        "command index downloaded: {} ({} bytes)",
        database.display(),
        std::fs::metadata(&database).map_or(0, |meta| meta.len())
    );
    Ok(())
}

fn attributes(listing: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    listing
        .lines()
        .map(str::trim)
        // In brackets is a package that only depends on the one with the program.
        .filter(|line| !line.is_empty() && !line.starts_with('('))
        .map(|line| match line.rsplit_once('.') {
            Some((attr, output)) if OUTPUTS.contains(&output) => attr,
            _ => line,
        })
        .filter(|attr| seen.insert(*attr))
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests;
