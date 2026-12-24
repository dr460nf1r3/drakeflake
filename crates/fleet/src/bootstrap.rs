//! `nixos-anywhere`: the options of one bootstrap and the argv built from them.

mod paths;
mod target;

use core::fmt;
use std::path::Path;

pub use paths::inside_flake;
use paths::{local_path, remote_path};
use serde::{Deserialize, Serialize};
pub use target::{BootstrapTarget, DEFAULT_SSH_PORT, Network, is_local_target};

use crate::checks::NodeName;
use crate::deploy::NixOption;

/// Runs this nixos-anywhere instead of the one the settings choose, as the self-test does with its stub.
pub const NIXOS_ANYWHERE_ENV: &str = "DRAKEFLAKE_NIXOS_ANYWHERE";
const MAX_SSH_OPTION: usize = 1024;

/// The steps of nixos-anywhere, in the order it runs them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Kexec,
    /// Destroys every file system on the disks of the node's disko config.
    Disko,
    Install,
    Reboot,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuildOn {
    #[default]
    Auto,
    Local,
    Remote,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HardwareConfig {
    #[default]
    None,
    NixosFacter,
    NixosGenerateConfig,
}

/// The options of `[fleet.bootstrap]`. A flag is left out where its value is nixos-anywhere's default.
#[expect(
    clippy::struct_excessive_bools,
    reason = "one on/off switch per nixos-anywhere flag, as the settings file spells them"
)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BootstrapOptions {
    pub phases: Vec<Phase>,
    pub build_on: BuildOn,
    pub hardware_config: HardwareConfig,
    pub copy_host_keys: bool,
    pub substitute_on_destination: bool,
    pub print_build_logs: bool,
    pub show_trace: bool,
    pub debug: bool,
}

/// `--disk-encryption-keys <remote> <local>`. DrakeFlake passes the local path and never reads the file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiskKey {
    pub remote: String,
    pub local: String,
}

/// What one run adds to the options. Only the hardware config path is remembered.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PerRun {
    /// Where `--generate-hardware-config` writes, inside the flake folder.
    pub hardware_path: String,
    pub extra_files: String,
    pub disk_keys: Vec<DiskKey>,
    pub kexec: String,
    pub ssh_options: Vec<String>,
    pub nix_options: Vec<NixOption>,
}

/// One bootstrap of `node` from the flake in `flake_dir`, which is also the cwd of the run.
#[derive(Debug, Clone, Copy)]
pub struct Bootstrap<'a> {
    pub flake_dir: &'a Path,
    pub node: &'a NodeName,
    pub target: &'a BootstrapTarget,
    pub options: &'a BootstrapOptions,
    pub run: &'a PerRun,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BootstrapRefusal {
    NoPhase,
    /// The flake attribute would read the name as more than one attribute.
    NodeName,
    HardwareWithoutPath,
    HardwareOutsideFlake,
    /// A picked path that is not absolute or holds control characters. Names the option.
    LocalPath(&'static str),
    RemotePath,
    SshOption,
}

impl Phase {
    pub const ALL: [Self; 4] = [Self::Kexec, Self::Disko, Self::Install, Self::Reboot];

    #[must_use = "only names the phase"]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Kexec => "kexec",
            Self::Disko => "disko",
            Self::Install => "install",
            Self::Reboot => "reboot",
        }
    }
}

impl BuildOn {
    const fn word(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Local => "local",
            Self::Remote => "remote",
        }
    }
}

impl HardwareConfig {
    const fn backend(self) -> Option<&'static str> {
        match self {
            Self::None => None,
            Self::NixosFacter => Some("nixos-facter"),
            Self::NixosGenerateConfig => Some("nixos-generate-config"),
        }
    }
}

impl Default for BootstrapOptions {
    fn default() -> Self {
        Self {
            phases: Phase::ALL.to_vec(),
            build_on: BuildOn::default(),
            hardware_config: HardwareConfig::default(),
            copy_host_keys: true,
            substitute_on_destination: true,
            print_build_logs: false,
            show_trace: false,
            debug: false,
        }
    }
}

impl BootstrapOptions {
    /// The phases in nixos-anywhere's order, each once.
    #[must_use = "only reads the phases"]
    pub fn phases(&self) -> Vec<Phase> {
        let mut phases = self.phases.clone();
        phases.sort_unstable();
        phases.dedup();
        phases
    }

    /// Whether these options can run for some target, so they are worth remembering.
    pub fn check(&self, flake_dir: &Path, run: &PerRun) -> Result<(), BootstrapRefusal> {
        if self.phases.is_empty() {
            return Err(BootstrapRefusal::NoPhase);
        }

        hardware(&mut Vec::new(), flake_dir, self.hardware_config, run)
    }

    /// Whether the run destroys the file systems on the node's disks.
    #[must_use = "only reads the phases"]
    pub fn wipes_disks(&self) -> bool {
        self.phases.contains(&Phase::Disko)
    }

    /// Whether the node's old system is gone after the run. Booting the installer alone keeps it.
    #[must_use = "only reads the phases"]
    pub fn replaces_system(&self) -> bool {
        self.wipes_disks() || self.phases.contains(&Phase::Install)
    }
}

impl fmt::Display for BootstrapRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoPhase => f.write_str("Choose at least one phase."),
            Self::NodeName => f.write_str(
                "nixos-anywhere cannot install this node: its name may hold only letters, digits, dots, dashes and underscores.",
            ),
            Self::HardwareWithoutPath => {
                f.write_str("Choose where the hardware config is written.")
            }
            Self::HardwareOutsideFlake => {
                f.write_str("The hardware config must be written inside the flake folder.")
            }
            Self::LocalPath(option) => write!(
                f,
                "The path for {option} must be an absolute path without control characters."
            ),
            Self::RemotePath => f.write_str(
                "A disk key path on the node must be absolute and may hold only letters, digits and the characters . _ - + = @ % / in it.",
            ),
            Self::SshOption => f.write_str(
                "An ssh option must look like Name=value and must not start with a dash.",
            ),
        }
    }
}

impl core::error::Error for BootstrapRefusal {}

/// The arguments after the nixos-anywhere program. The flake is `.`, since the run's cwd is the
/// flake folder, so a folder name with spaces or `#` never reaches the flake reference.
pub fn bootstrap_args(bootstrap: &Bootstrap<'_>) -> Result<Vec<String>, BootstrapRefusal> {
    let Bootstrap {
        flake_dir,
        node,
        target,
        options,
        run,
    } = *bootstrap;

    let name_ok = node
        .as_str()
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || "-_.".contains(ch));

    if !name_ok {
        return Err(BootstrapRefusal::NodeName);
    }

    let phases = options.phases();

    if phases.is_empty() {
        return Err(BootstrapRefusal::NoPhase);
    }

    let mut args = Vec::new();

    if phases != Phase::ALL {
        let words: Vec<&str> = phases.iter().map(|phase| phase.word()).collect();
        args.extend(["--phases".to_owned(), words.join(",")]);
    }

    if options.build_on != BuildOn::Auto {
        args.extend(["--build-on".to_owned(), options.build_on.word().to_owned()]);
    }

    hardware(&mut args, flake_dir, options.hardware_config, run)?;

    let mut flag = |on: bool, name: &str| {
        if on {
            args.push(name.to_owned());
        }
    };

    flag(options.copy_host_keys, "--copy-host-keys");
    flag(
        !options.substitute_on_destination,
        "--no-substitute-on-destination",
    );
    flag(options.print_build_logs, "--print-build-logs");
    flag(options.show_trace, "--show-trace");
    flag(options.debug, "--debug");

    per_run(&mut args, run)?;

    args.extend([
        "--flake".to_owned(),
        format!(".#{}", node.as_str()),
        "--target-host".to_owned(),
        target.login(),
    ]);

    if target.port() != DEFAULT_SSH_PORT {
        args.extend(["--ssh-port".to_owned(), target.port().to_string()]);
    }

    Ok(args)
}

fn hardware(
    args: &mut Vec<String>,
    flake_dir: &Path,
    config: HardwareConfig,
    run: &PerRun,
) -> Result<(), BootstrapRefusal> {
    let Some(backend) = config.backend() else {
        return Ok(());
    };

    let path = Some(run.hardware_path.as_str())
        .filter(|path| !path.is_empty())
        .ok_or(BootstrapRefusal::HardwareWithoutPath)?;

    if !inside_flake(flake_dir, Path::new(path)) {
        return Err(BootstrapRefusal::HardwareOutsideFlake);
    }

    args.extend([
        "--generate-hardware-config".to_owned(),
        backend.to_owned(),
        path.to_owned(),
    ]);

    Ok(())
}

fn per_run(args: &mut Vec<String>, run: &PerRun) -> Result<(), BootstrapRefusal> {
    if !run.extra_files.is_empty() {
        let path = local_path(&run.extra_files, "--extra-files")?;
        args.extend(["--extra-files".to_owned(), path]);
    }

    for key in &run.disk_keys {
        let remote = remote_path(&key.remote)?;
        let local = local_path(&key.local, "--disk-encryption-keys")?;
        args.extend(["--disk-encryption-keys".to_owned(), remote, local]);
    }

    if !run.kexec.is_empty() {
        let path = local_path(&run.kexec, "--kexec")?;
        args.extend(["--kexec".to_owned(), path]);
    }

    for option in &run.ssh_options {
        if !ssh_option_ok(option) {
            return Err(BootstrapRefusal::SshOption);
        }

        args.extend(["--ssh-option".to_owned(), option.clone()]);
    }

    for option in &run.nix_options {
        args.extend([
            "--option".to_owned(),
            option.name().to_owned(),
            option.value().to_owned(),
        ]);
    }

    Ok(())
}

/// `Name=value` or `Name value`, as `ssh -o` reads it.
fn ssh_option_ok(option: &str) -> bool {
    let name_len = option.find(['=', ' ']).unwrap_or_default();

    name_len > 0
        && option.len() <= MAX_SSH_OPTION
        && option
            .get(..name_len)
            .is_some_and(|name| name.chars().all(|ch| ch.is_ascii_alphanumeric()))
        && !option.chars().any(char::is_control)
}

#[cfg(test)]
mod tests;
