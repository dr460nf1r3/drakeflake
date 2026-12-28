//! A daily vulnix scan of the running system. Only entries the Vulnerabilities page did not show
//! yet are news, since vulnix lists many that do not matter.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use drakeflake_config::Config;
use drakeflake_exec::unix_now;
use drakeflake_flake::Nix;
use drakeflake_vulnix::{PackageCve, Report, Store, VulnixError};

use crate::evaluate::lower_priority;
use crate::pulls::Ask;
use crate::run::daily::{Checked, DAY};

const PROGRAM: &str = "vulnix";
/// A notification names this many entries.
const SHOWN: usize = 3;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Vulnerabilities {
    pub(crate) unseen: BTreeSet<PackageCve>,
    /// The page gets vulnix with its first scan. The tray builds nothing.
    pub(crate) needs_first_scan: bool,
}

impl Vulnerabilities {
    #[must_use = "this only builds the line"]
    pub fn note(&self) -> Option<String> {
        if self.needs_first_scan {
            return Some("Vulnerabilities: check once in DrakeFlake to start".to_owned());
        }

        match self.unseen.len() {
            0 => None,
            1 => self
                .unseen
                .first()
                .map(|entry| format!("New vulnerability: {}", named(entry))),
            count => Some(format!("{count} new vulnerabilities")),
        }
    }
}

pub fn check_vulnerabilities(nix: &Nix, _: &Config, ask: Ask) -> Checked<Vulnerabilities> {
    let Ok(system) = Path::new("/run/current-system").canonicalize() else {
        return Checked::default();
    };

    let vulnix = find_vulnix();
    let scan = vulnix.as_deref().map(|vulnix| {
        |data: &Path| {
            lower_priority();
            drakeflake_log::info!("looking for known vulnerabilities");
            drakeflake_vulnix::scan(nix.context(), vulnix, system, data, unix_now())
        }
    });

    Store::user()
        .and_then(|store| check_in(&store, scan, ask, unix_now()))
        .inspect_err(|error| drakeflake_log::warn!("vulnerabilities not read: {error}"))
        .unwrap_or_default()
}

/// `scan` gets the folder of the downloaded CVEs, and is `None` without vulnix.
fn check_in(
    store: &Store,
    scan: Option<impl FnOnce(&Path) -> Result<Report, VulnixError>>,
    ask: Ask,
    now: i64,
) -> Result<Checked<Vulnerabilities>, VulnixError> {
    let known = store.report();

    let before = match &known {
        Some(report) => store.unseen(report)?,
        None => BTreeSet::new(),
    };

    let due = ask == Ask::WhenDue && known.is_none_or(|report| is_old(&report, now));
    let needs_first_scan = scan.is_none();

    let Some(scan) = scan.filter(|_| due) else {
        return Ok(Checked {
            state: Vulnerabilities {
                unseen: before,
                needs_first_scan,
            },
            ..Checked::default()
        });
    };

    let unseen = match scan(&store.data()) {
        Ok(report) => {
            if let Err(error) = store.save_report(&report) {
                drakeflake_log::warn!("the vulnerability report is not kept: {error}");
            }

            store.unseen(&report)?
        }
        Err(error) => {
            drakeflake_log::warn!("vulnerabilities not checked: {error}");
            before.clone()
        }
    };

    let news: Vec<&PackageCve> = unseen.difference(&before).collect();

    Ok(Checked {
        news: notification(&news),
        state: Vulnerabilities {
            unseen,
            needs_first_scan,
        },
        tried: true,
    })
}

const fn is_old(report: &Report, now: i64) -> bool {
    report.scanned_at <= now.saturating_sub_unsigned(DAY.as_secs())
}

/// The one on the `PATH`, or the one the page built.
fn find_vulnix() -> Option<PathBuf> {
    let installed =
        std::env::var_os("PATH").and_then(|paths| drakeflake_fs::find_in_path(&paths, PROGRAM));

    installed.or_else(|| {
        let built = drakeflake_fs::cache_dir()
            .ok()?
            .join("tools")
            .join(PROGRAM)
            .join("bin")
            .join(PROGRAM);

        drakeflake_fs::is_executable_file(&built).then_some(built)
    })
}

fn notification(news: &[&PackageCve]) -> Option<(String, String)> {
    let title = match news.len() {
        0 => return None,
        1 => "New vulnerability".to_owned(),
        count => format!("{count} new vulnerabilities"),
    };

    let more = news.len().saturating_sub(SHOWN);
    let lines: Vec<String> = news
        .iter()
        .take(SHOWN)
        .map(|entry| named(entry))
        .chain((more > 0).then(|| format!("and {more} more")))
        .collect();

    Some((title, lines.join("\n")))
}

fn named(entry: &PackageCve) -> String {
    format!("{} ({})", entry.package, entry.cve)
}

#[cfg(test)]
mod tests;
