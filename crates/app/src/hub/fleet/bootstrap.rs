//! Installs NixOS on a node with nixos-anywhere, in the pty as the one exclusive operation.

#[cfg(test)]
mod tests;

use core::net::IpAddr;
use core::sync::atomic::{AtomicBool, Ordering};
use std::ffi::OsString;
use std::net::{ToSocketAddrs as _, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_exec::LineSink;
use drakeflake_file::resolve_existing;
use drakeflake_flake::SystemKind;
use drakeflake_fleet::{
    Bootstrap, BootstrapOptions, BootstrapTarget, HardwareConfig, Network, Node, NodeName, PerRun,
    Phase, SshTarget, bootstrap_args, is_local_target,
};

use super::check::NodeCheck;
use super::deploy::{Report, deploy_dir, reporter};
use super::records::{RecordFile, flake_key};
use super::upkeep::Upkeep;
use super::{FleetMsg, FleetProblem, programs};
use crate::hub::argv::echo;
use crate::hub::busy::Busy;
use crate::hub::commit::{FileInGit, commit_written};
use crate::hub::host_list::hosts_of;
use crate::hub::operations::{Exclusive, Operation, Outcome};
use crate::hub::{CacheUse, Hub, HubError};

const MISSING: &str = "nixos-anywhere is not installed. Add pkgs.nixos-anywhere to your packages, or set DRAKEFLAKE_NIXOS_ANYWHERE to its path.";

/// A step of nixos-anywhere.
const DISKO_STARTS: &str = "Formatting hard drive with disko";

const CANCELLED: &str = "The install was cancelled before it started.";

/// What the sheet confirmed: the hive node, where to log in and the options of this run.
#[derive(Debug, Clone)]
pub struct BootstrapRequest {
    pub node: Node,
    pub local_host: Option<String>,
    pub target: BootstrapTarget,
    pub options: BootstrapOptions,
    pub run: PerRun,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bootstrapped {
    /// The key of the flake folder the install ran in, so the page can tell flakes apart.
    pub flake: String,
    pub node: String,
    pub end: BootstrapEnd,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BootstrapEnd {
    /// Refused, cancelled before the start, or the program is missing. Holds why, as the Console does.
    NotStarted(String),
    Ran {
        outcome: Outcome,
        /// disko began to format the disks.
        wiped: bool,
        /// The node's old system is gone, and with it the point of its roll back record.
        replaced: bool,
        /// The hardware config that nixos-anywhere wrote into the flake.
        hardware: Option<PathBuf>,
    },
}

/// An install that passed every check without a file.
struct Asked {
    /// As the page opened it, which can be a link. Its key tells flakes apart.
    dir: PathBuf,
    name: NodeName,
    request: BootstrapRequest,
}

/// An install with every link resolved, ready for the argv.
struct Job<'a> {
    asked: &'a Asked,
    dir: PathBuf,
    args: Vec<String>,
    hardware: Option<PathBuf>,
}

impl Asked {
    fn new(dir: PathBuf, request: BootstrapRequest) -> Result<Self, HubError> {
        let node = &request.node;

        if node.is_this_machine(request.local_host.as_deref()) {
            return Err(HubError::invalid(format!(
                "{} is this machine. DrakeFlake never installs over the system it runs on.",
                node.name
            )));
        }

        let name = node
            .name
            .parse()
            .map_err(|_refused| HubError::invalid(format!("{} cannot be installed.", node.name)))?;

        Ok(Self { dir, name, request })
    }

    /// Resolves the links of the flake folder and the hardware config, or says why the options
    /// cannot run.
    fn job(&self) -> Result<Job<'_>, String> {
        let BootstrapRequest {
            node: _,
            local_host: _,
            target,
            options,
            run,
        } = &self.request;

        let dir = self.dir.canonicalize().unwrap_or_else(|_| self.dir.clone());

        // Collecting the components drops the slash that an existing file gets at its end.
        let hardware: PathBuf = resolve_existing(Path::new(&run.hardware_path))
            .components()
            .collect();

        let run = PerRun {
            hardware_path: hardware.to_string_lossy().into_owned(),
            ..run.clone()
        };

        let args = bootstrap_args(&Bootstrap {
            flake_dir: &dir,
            node: &self.name,
            target,
            options,
            run: &run,
        })
        .map_err(|refusal| refusal.to_string())?;

        Ok(Job {
            asked: self,
            dir,
            args,
            hardware: (options.hardware_config != HardwareConfig::None).then_some(hardware),
        })
    }
}

impl Exclusive {
    fn install(&self, asked: &Asked, report: &Report) -> Outcome {
        match asked.job() {
            Ok(job) => self.bootstrap(&job, report),
            Err(refusal) => self.not_started(asked, &refusal, report),
        }
    }

    fn bootstrap(&self, job: &Job<'_>, report: &Report) -> Outcome {
        let settings = self.session().fleet_settings();
        let located = programs(self.nix(), self.console(), &settings).nixos_anywhere(&job.dir);

        let program = match located {
            Ok(Some(program)) => program,
            Ok(None) => return self.not_started(job.asked, MISSING, report),
            Err(problem) if problem.is_cancelled() => {
                return self.not_started(job.asked, CANCELLED, report);
            }
            Err(FleetProblem::InputBuild(error)) => {
                let why = format!(
                    "The nixos-anywhere input of the flake does not build: {error} In Settings → Integrations, set nixos-anywhere to the one in PATH."
                );

                return self.not_started(job.asked, &why, report);
            }
            Err(problem) => return self.not_started(job.asked, &problem.to_string(), report),
        };

        if let Some(refusal) = self.no_configuration(job) {
            return self.not_started(job.asked, &refusal, report);
        }

        self.bootstrap_with(&program, job, report)
    }

    /// Runs `program` with the job's argv, then commits the hardware config and checks the node.
    fn bootstrap_with(&self, program: &Path, job: &Job<'_>, report: &Report) -> Outcome {
        let BootstrapRequest {
            node: _,
            local_host,
            target,
            options,
            run: _,
        } = &job.asked.request;

        let network = Network {
            resolve: &resolve,
            has_address: &has_address,
        };

        if is_local_target(target.host(), local_host.as_deref(), &network) {
            let why = format!(
                "The target host {} is this machine. DrakeFlake never installs over the system it runs on.",
                target.host()
            );

            return self.not_started(job.asked, &why, report);
        }

        if self.is_cancelled() {
            return self.not_started(job.asked, CANCELLED, report);
        }

        let args: Vec<OsString> = job.args.iter().map(OsString::from).collect();
        self.console().log(echo(program.as_os_str(), &args));

        let wiped = Arc::new(AtomicBool::new(false));
        let seen = Arc::clone(&wiped);
        let lines = LineSink::new(move |line| {
            if line.contains(DISKO_STARTS) {
                seen.store(true, Ordering::Relaxed);
            }
        });

        let outcome = self.stream_pty_lines(program.as_os_str(), &args, &job.dir, lines);
        let hardware = job
            .hardware
            .clone()
            .filter(|path| outcome == Outcome::Succeeded && path.exists());

        if let Some(path) = &hardware {
            self.keep_hardware(job, path);
        }

        let replaced = outcome == Outcome::Succeeded && options.replaces_system();

        if replaced && let Some(file) = RecordFile::for_hub(self.hub().caches()) {
            self.clear_record(&file, &job.asked.dir, &job.asked.name, report);
        }

        if outcome == Outcome::Succeeded {
            self.check_new_node(job, report);
        }

        report(bootstrapped(
            job.asked,
            BootstrapEnd::Ran {
                outcome,
                wiped: wiped.load(Ordering::Relaxed),
                replaced,
                hardware,
            },
        ));
        outcome
    }

    fn not_started(&self, asked: &Asked, why: &str, report: &Report) -> Outcome {
        let outcome = self.stopped_early();

        self.console()
            .error(format!("Fleet: nixos-anywhere was not started. {why}"));
        report(bootstrapped(
            asked,
            BootstrapEnd::NotStarted(why.to_owned()),
        ));
        outcome
    }

    /// nixos-anywhere installs only a `nixosConfigurations` entry. Without a readable host list,
    /// nixos-anywhere reports a missing entry itself.
    fn no_configuration(&self, job: &Job<'_>) -> Option<String> {
        let flake = job.dir.to_string_lossy();
        let hosts = hosts_of(self.hub().services(), self.nix(), &flake, CacheUse::Reuse)
            .inspect_err(|error| log::warn!("bootstrap without a host list: {error}"))
            .ok()?;

        let listed = hosts
            .iter()
            .any(|host| host.kind == SystemKind::NixOs && host.name == job.asked.name.as_str());

        (!listed).then(|| {
            format!(
                "The flake has no nixosConfigurations.{} entry, which nixos-anywhere installs.",
                job.asked.name.as_str()
            )
        })
    }

    /// The flake sees only files that git knows, so the new file is committed or named.
    fn keep_hardware(&self, job: &Job<'_>, path: &Path) {
        let body = format!(
            "- {} written by nixos-anywhere for {}",
            path.strip_prefix(&job.dir).unwrap_or(path).display(),
            job.asked.name.as_str()
        );

        match commit_written(self, &job.dir, path, &body) {
            FileInGit::Committed | FileInGit::Known => {}
            FileInGit::Unknown => self.console().warn(format!(
                "nixos-anywhere wrote {}. Add it to git, since the flake sees only files that git knows.",
                path.display()
            )),
        }
    }

    /// A status check at the node's `targetHost`, where the new system now answers.
    fn check_new_node(&self, job: &Job<'_>, report: &Report) {
        if SshTarget::try_from(&job.asked.request.node).is_err() {
            return;
        }

        let colmena = match self.deploy_colmena(&job.dir) {
            Ok(colmena) => colmena,
            Err(problem) => {
                self.console().warn(format!(
                    "Fleet: {} is not checked after the bootstrap. {problem}",
                    job.asked.name.as_str()
                ));
                return;
            }
        };

        if job.asked.request.options.phases.contains(&Phase::Reboot) {
            Upkeep::new(self, &colmena, &job.dir, report).wait_for_first_boot(&job.asked.name);
        }

        let check = NodeCheck {
            colmena: &colmena,
            dir: &job.dir,
            nix: self.nix(),
            when: "after the install",
        };

        _ = self.check_nodes(&check, &[job.asked.name.as_str().to_owned()], report);
    }
}

fn bootstrapped(asked: &Asked, end: BootstrapEnd) -> FleetMsg {
    FleetMsg::Bootstrapped(Bootstrapped {
        flake: flake_key(&asked.dir),
        node: asked.name.as_str().to_owned(),
        end,
    })
}

fn resolve(host: &str) -> Vec<IpAddr> {
    (host, 0)
        .to_socket_addrs()
        .map(|found| found.map(|address| address.ip()).collect())
        .unwrap_or_default()
}

/// Only an address of an interface can be bound. Nothing is sent.
fn has_address(address: IpAddr) -> bool {
    UdpSocket::bind((address, 0)).is_ok()
}

/// Starts nixos-anywhere for one node. It never runs for this machine, and unsaved changes refuse
/// it, since nixos-anywhere installs the flake as it is on disk.
pub fn bootstrap(owner: &Arc<Hub>, request: BootstrapRequest) -> Result<(), HubError> {
    let asked = Asked::new(deploy_dir(owner)?, request)?;
    let report = install_reporter(owner);

    log::info!("bootstrapping fleet node {}", asked.name.as_str());

    owner.spawn_exclusive(Operation::FleetBootstrap, move |run| {
        let _busy = Busy::with_fleet();
        run.install(&asked, &report)
    })
}

/// The end of the install is posted even after a new load, since the hardware config it wrote
/// still has to be read. The page drops it when it shows another flake.
fn install_reporter(owner: &Arc<Hub>) -> Report {
    let hub = Arc::clone(owner);
    let current = reporter(owner, owner.session().generation());

    Arc::new(move |message| {
        if matches!(message, FleetMsg::Bootstrapped(_)) {
            hub.mail().fleet.post(message);
        } else {
            current(message);
        }
    })
}
