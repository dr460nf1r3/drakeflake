//! Files encrypted with sops and the secrets sops-nix makes of them, for the Secrets page.
//!
//! sops runs in a terminal of its own, so no secret reaches the app or its log.

use core::fmt;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use drakeflake_evaluate::secrets_current;
use drakeflake_exec::Context;
use drakeflake_file::FileError;
use drakeflake_flake::{DeclaredSecret, FlakeError, Nix, Secrets, SopsScope, Target};
use drakeflake_git::{FileState, file_state};
use drakeflake_sops::Encrypted;

use super::Hub;
use super::editor::local_copy;
use super::ids::TargetEpoch;
use super::setup::relative_to;
use super::terminal::{self, LaunchError, quote};
use super::try_package::{ToolError, find_or_build};

const RULES: &str = ".sops.yaml";

/// sops keeps whole files in memory, so nobody has larger ones.
const MAX_SIZE: u64 = 4 << 20;

#[derive(Debug)]
pub enum SecretsMsg {
    /// Another flake or host is loading.
    Reset,
    Files {
        target: Option<Target>,
        files: Vec<SecretFile>,
        has_rules: bool,
    },
    Declared(Result<Box<Declared>, FlakeError>),
    /// Nothing was read, since no system is loaded yet.
    NoTarget,
    Failed(SecretsError),
}

#[derive(Debug)]
pub struct SecretFile {
    pub path: PathBuf,
    /// Below the flake.
    pub name: String,
    pub encrypted: Encrypted,
    /// Nix does not see new files of a repository before `git add`.
    pub untracked: bool,
}

#[derive(Debug, Clone)]
pub struct PlacedSecret {
    pub secret: DeclaredSecret,
    /// The file in the flake folder. `None` for one of another flake.
    pub file: Option<PathBuf>,
}

#[derive(Debug)]
pub struct PlacedScope {
    pub scope: SopsScope,
    /// The default file in the flake folder.
    pub file: Option<PathBuf>,
}

#[derive(Debug, Default)]
pub struct Declared {
    pub secrets: Vec<PlacedSecret>,
    /// Empty without the sops-nix module.
    pub scopes: Vec<PlacedScope>,
    pub users: Vec<String>,
    pub logins: Vec<String>,
    pub groups: Vec<String>,
    pub services: Vec<String>,
    pub agenix: bool,
}

impl Declared {
    fn placed(read: Secrets, dir: Option<&Path>) -> Self {
        let place = |file: &str| {
            let dir = dir?;
            local_copy(file, dir).filter(|file| file.starts_with(dir))
        };

        Self {
            secrets: read
                .secrets
                .into_iter()
                .map(|secret| PlacedSecret {
                    file: place(&secret.file),
                    secret,
                })
                .collect(),
            scopes: read
                .scopes
                .into_iter()
                .map(|scope| PlacedScope {
                    file: place(&scope.file),
                    scope,
                })
                .collect(),
            users: read.users,
            logins: read.logins,
            groups: read.groups,
            services: read.services,
            agenix: read.agenix,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SopsAction {
    Edit,
    UpdateKeys,
}

#[derive(Debug)]
pub enum SecretsError {
    NotLocal,
    NoFiles,
    Outside(PathBuf),
    BadName,
    Exists(String),
    Folder(std::io::Error),
    Tool(ToolError),
    Terminal(LaunchError),
    Git(FileError),
}

impl fmt::Display for SecretsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotLocal => f.write_str("Secrets can only be edited in a local flake directory."),
            Self::NoFiles => f.write_str("No file is selected."),
            Self::Outside(file) => write!(f, "{} is not a file of this flake.", file.display()),
            Self::BadName => {
                f.write_str("The name must be a path inside the flake, such as secrets/wifi.yaml.")
            }
            Self::Exists(name) => write!(f, "{name} exists already."),
            Self::Folder(error) => write!(f, "Cannot create the folder: {error}"),
            Self::Tool(error) => error.fmt(f),
            Self::Terminal(error) => write!(f, "Cannot open a terminal: {error}"),
            Self::Git(error) => write!(f, "Cannot add the file to git: {error}"),
        }
    }
}

impl core::error::Error for SecretsError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::NotLocal | Self::NoFiles | Self::Outside(_) | Self::BadName | Self::Exists(_) => {
                None
            }
            Self::Folder(error) => Some(error),
            Self::Tool(error) => Some(error),
            Self::Terminal(error) => Some(error),
            Self::Git(error) => Some(error),
        }
    }
}

pub fn load_files(hub: &Arc<Hub>) {
    let epoch = hub.session().target_epoch();

    hub.spawn_background("secret-files", move |hub, nix| post_files(hub, nix, epoch));
}

pub fn load_declared(hub: &Arc<Hub>) {
    let epoch = hub.session().target_epoch();

    hub.spawn_background("secrets", move |hub, nix| {
        let Some(target) = hub.target() else {
            hub.post_about_target(epoch, |mail| mail.secrets.post(SecretsMsg::NoTarget));
            return;
        };

        let _activity = hub.console().activity("secrets", "Reading the secrets…");
        let dir = target.local_dir();

        let declared = secrets_current(nix, &target, &hub.caches().for_target(&target))
            .inspect_err(|error| log::warn!("no list of secrets: {error}"))
            .map(|read| Box::new(Declared::placed(read, dir.as_deref())));

        hub.post_about_target(epoch, |mail| {
            mail.secrets.post(SecretsMsg::Declared(declared));
        });
    });
}

pub fn run(hub: &Arc<Hub>, action: SopsAction, files: Vec<PathBuf>) {
    hub.spawn_background("sops", move |hub, nix| {
        report(hub, open_sops(hub, nix, action, &files));
    });
}

/// The folder has to exist before sops starts, which otherwise fails only after the text is typed.
pub fn create(hub: &Arc<Hub>, name: &str) -> Result<(), SecretsError> {
    let dir = flake_dir(hub)?;
    let file = new_file(&dir, name)?;

    hub.spawn_background("sops", move |hub, nix| {
        let opened = file
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .map_err(SecretsError::Folder)
            .and_then(|()| open_terminal(hub, nix, SopsAction::Edit, &dir, &[file]));

        report(hub, opened);
    });

    Ok(())
}

pub fn add_to_git(hub: &Arc<Hub>, file: PathBuf) {
    let epoch = hub.session().target_epoch();

    hub.spawn_background("track-secret", move |hub, nix| {
        let added = flake_dir(hub)
            .and_then(|dir| inside(&dir, &file))
            .and_then(|()| {
                drakeflake_file::git_track(nix.context(), &file).map_err(SecretsError::Git)
            });

        report(hub, added);
        post_files(hub, nix, epoch);
    });
}

fn report(hub: &Hub, result: Result<(), SecretsError>) {
    if let Err(error) = result {
        log::warn!("secrets: {error}");
        hub.mail.secrets.post(SecretsMsg::Failed(error));
    }
}

/// The folder of the generated file below the flake. `None` for a file outside of it.
pub fn entry_folder(hub: &Hub) -> Option<PathBuf> {
    let dir = flake_dir(hub).ok()?;
    let entry = relative_to(&hub.managed_file().ok()?, &dir)?;

    entry.parent().map(Path::to_owned)
}

fn flake_dir(hub: &Hub) -> Result<PathBuf, SecretsError> {
    hub.target()
        .and_then(|target| target.local_dir())
        .ok_or(SecretsError::NotLocal)
}

fn post_files(hub: &Arc<Hub>, nix: &Nix, epoch: TargetEpoch) {
    let target = hub.target();
    let dir = target.as_ref().and_then(Target::local_dir);

    let files = SecretsMsg::Files {
        files: dir
            .as_deref()
            .map(|dir| secret_files(nix.context(), dir))
            .unwrap_or_default(),
        has_rules: dir.is_some_and(|dir| dir.ancestors().any(|dir| dir.join(RULES).is_file())),
        target,
    };

    hub.post_about_target(epoch, |mail| mail.secrets.post(files));
}

fn secret_files(exec: &Context, dir: &Path) -> Vec<SecretFile> {
    drakeflake_file::all_files(exec, dir)
        .into_iter()
        .filter_map(|path| {
            path.metadata().ok().filter(|meta| meta.len() <= MAX_SIZE)?;

            let text = std::fs::read_to_string(&path).ok()?;
            let encrypted = Encrypted::parse(&path, &text)?;

            Some(SecretFile {
                name: path.strip_prefix(dir).ok()?.to_str()?.to_owned(),
                untracked: file_state(exec, &path) == FileState::Untracked,
                encrypted,
                path,
            })
        })
        .collect()
}

fn open_sops(
    hub: &Hub,
    nix: &Nix,
    action: SopsAction,
    files: &[PathBuf],
) -> Result<(), SecretsError> {
    let dir = flake_dir(hub)?;

    if files.is_empty() {
        return Err(SecretsError::NoFiles);
    }

    files.iter().try_for_each(|file| inside(&dir, file))?;
    open_terminal(hub, nix, action, &dir, files)
}

fn open_terminal(
    hub: &Hub,
    nix: &Nix,
    action: SopsAction,
    dir: &Path,
    files: &[PathBuf],
) -> Result<(), SecretsError> {
    let sops = find_or_build(nix, hub.target().as_ref(), "sops").map_err(SecretsError::Tool)?;

    terminal::open(&script(&sops, action, dir, files)).map_err(SecretsError::Terminal)
}

fn inside(dir: &Path, file: &Path) -> Result<(), SecretsError> {
    (file.is_file() && drakeflake_file::is_inside(dir, file))
        .then_some(())
        .ok_or_else(|| SecretsError::Outside(file.to_owned()))
}

fn new_file(dir: &Path, name: &str) -> Result<PathBuf, SecretsError> {
    let name = name.trim();
    let is_plain = Path::new(name)
        .components()
        .all(|part| matches!(part, Component::Normal(_)));

    if name.is_empty() || name.ends_with('/') || !is_plain || name.contains(char::is_control) {
        return Err(SecretsError::BadName);
    }

    let file = dir.join(name);

    if file.symlink_metadata().is_ok() {
        return Err(SecretsError::Exists(name.to_owned()));
    }

    Ok(file)
}

/// sops looks for its rules from the working directory up. It ends with 200 when nothing was changed.
fn script(sops: &Path, action: SopsAction, dir: &Path, files: &[PathBuf]) -> String {
    let quoted = |path: &Path| quote(&path.to_string_lossy());

    let list = files
        .iter()
        .map(|file| quoted(file))
        .collect::<Vec<_>>()
        .join(" ");

    let command = match action {
        SopsAction::Edit => quoted(sops),
        SopsAction::UpdateKeys => format!("{} updatekeys", quoted(sops)),
    };

    let wait = match action {
        SopsAction::Edit => "[ $failed -eq 0 ] || ",
        SopsAction::UpdateKeys => "",
    };

    format!(
        "cd {} || exit; failed=0; for file in {list}; do echo \"$file\"; {command} \"$file\"; status=$?; case $status in 0|200) ;; *) echo \"Failed (exit $status).\"; failed=1 ;; esac; done; {wait}{{ printf 'Press Enter to close.'; read -r _; }}",
        quoted(dir)
    )
}

#[cfg(test)]
mod tests;
