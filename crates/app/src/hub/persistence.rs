mod error;

use core::time::Duration;
use std::path::PathBuf;
use std::sync::Arc;

use drakeflake_exec::{Context, Invocation};
use drakeflake_flake::Persistence;
use drakeflake_scan::{ScanLimits, ScanNode};
use drakeflake_state::ManagedState;
pub use error::PersistenceError;

use super::argv::arg;
use super::{Hub, helper_path};

const SCAN_TIMEOUT: Duration = Duration::from_secs(600);

const MAX_SCAN_JSON: usize = 32 * 1024 * 1024;

#[derive(Debug)]
pub enum PersistenceMsg {
    /// Another flake or host is loading.
    Reset,
    Loaded(Result<Option<Persistence>, PersistenceError>),
    Scanned(Result<Scan, PersistenceError>),
    /// The managed file as saved and with the staged changes merged in.
    Changes {
        saved: Box<ManagedState>,
        plan: Box<ManagedState>,
    },
}

#[derive(Debug)]
pub struct Scan {
    pub tree: ScanNode,
    pub file_system: Option<String>,
    pub snapshot: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Snapshot {
    Compare,
    Skip,
}

struct TestRoot {
    root: PathBuf,
    snapshot: Option<PathBuf>,
}

impl TestRoot {
    fn from_env() -> Option<Self> {
        let root = std::env::var_os("DRAKEFLAKE_PERSIST_ROOT")?;

        Some(Self {
            root: PathBuf::from(root),
            snapshot: std::env::var_os("DRAKEFLAKE_PERSIST_SNAPSHOT").map(PathBuf::from),
        })
    }

    fn scan(&self, snapshot: Snapshot) -> Result<Scan, PersistenceError> {
        let snapshot = self
            .snapshot
            .as_deref()
            .filter(|_| snapshot == Snapshot::Compare);

        let tree = drakeflake_scan::scan(&self.root, snapshot, &[], ScanLimits::default())
            .map_err(PersistenceError::Scan)?;

        Ok(Scan {
            tree,
            file_system: Some("test".to_owned()),
            snapshot: snapshot.is_some(),
        })
    }
}

pub fn load_persistence(owner: &Arc<Hub>) {
    let epoch = owner.session().target_epoch();

    owner.spawn_background("persistence", move |hub, nix| {
        let result = hub
            .target()
            .ok_or(PersistenceError::NoTarget)
            .and_then(|target| {
                drakeflake_evaluate::persistence_current(
                    nix,
                    &target,
                    &hub.caches().for_target(&target),
                )
                .map_err(PersistenceError::Evaluate)
            });

        if let Err(error) = &result {
            log::warn!("persisted entries: {error}");
        }

        hub.post_about_target(epoch, |mail| {
            mail.persistence.post(PersistenceMsg::Loaded(result));
        });
    });
}

pub fn scan_ephemeral(owner: &Arc<Hub>, subvolume: Option<String>) {
    owner.spawn_background("scan-ephemeral", move |hub, nix| {
        let result = scan(nix.context(), subvolume.as_deref());

        match &result {
            Ok(scan) => log::info!(
                "scanned {} ephemeral files on {} ({} bytes, {} top-level entries, {} hidden)",
                scan.tree.files,
                scan.file_system
                    .as_deref()
                    .unwrap_or("an unknown file system"),
                scan.tree.size,
                scan.tree.children.len(),
                scan.tree.hidden
            ),
            Err(error) => log::warn!("scan of the root file system: {error}"),
        }

        hub.mail.persistence.post(PersistenceMsg::Scanned(result));
    });
}

pub fn snapshot_offered() -> bool {
    TestRoot::from_env().map_or_else(
        || offers_snapshot(root_file_system().as_deref()),
        |test| test.snapshot.is_some(),
    )
}

fn root_file_system() -> Option<String> {
    drakeflake_scan::root_file_system()
        .inspect_err(|err| log::warn!("the root file system is unknown: {err}"))
        .ok()
        .flatten()
}

fn offers_snapshot(file_system: Option<&str>) -> bool {
    file_system == Some("btrfs")
}

fn scan(exec: &Context, subvolume: Option<&str>) -> Result<Scan, PersistenceError> {
    TestRoot::from_env().map_or_else(
        || scan_elevated(exec, subvolume),
        |test| {
            test.scan(if subvolume.is_some() {
                Snapshot::Compare
            } else {
                Snapshot::Skip
            })
        },
    )
}

fn scan_elevated(exec: &Context, subvolume: Option<&str>) -> Result<Scan, PersistenceError> {
    let file_system = root_file_system();
    let compared = subvolume.filter(|_| offers_snapshot(file_system.as_deref()));
    let helper = helper_path().ok_or(PersistenceError::NoHelper)?;

    let elevation = drakeflake_file::find_elevation(drakeflake_file::Prompt::DialogOnly)
        .ok_or(PersistenceError::NoElevation)?;

    let mut command = elevation.prefix();

    command.extend([arg(&helper), arg("scan-ephemeral")]);
    command.extend(compared.map(arg));

    let (program, args) = command
        .split_first()
        .ok_or(PersistenceError::EmptyCommand)?;

    let captured = exec
        .run(Invocation::new(program, args, SCAN_TIMEOUT).max_output(MAX_SCAN_JSON))
        .map_err(PersistenceError::Run)?;

    if !captured.success() {
        return Err(PersistenceError::Refused(
            captured.stderr().trim().to_owned(),
        ));
    }

    let tree = serde_json::from_str(captured.stdout()).map_err(PersistenceError::Unexpected)?;

    Ok(Scan {
        tree,
        file_system,
        snapshot: compared.is_some(),
    })
}

#[cfg(test)]
mod tests;
