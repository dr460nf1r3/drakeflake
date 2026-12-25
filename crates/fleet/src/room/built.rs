use core::time::Duration;
use std::fs;
use std::path::Path;

use drakeflake_exec::{Context, Invocation};

use super::{BootParts, PARTS};
use crate::checks::StorePath;

const QUERY_TIMEOUT: Duration = Duration::from_mins(2);
const MAX_OUTPUT: usize = 16 * 1024 * 1024;
const NIX_FEATURES: [&str; 2] = ["--extra-experimental-features", "nix-command"];
const CONTAINERS: &str = "etc/nixos-containers";
const BINDS: [&str; 2] = ["--bind=", "--bind-ro="];

/// A folder of the node that a NixOS container mounts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    pub container: String,
    pub path: String,
}

/// A system in the store of this machine, as far as the checks read it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BuiltSystem {
    /// Every store path with its size in bytes.
    pub closure: Vec<(StorePath, u64)>,
    pub parts: BootParts,
    /// Bytes of the kernel and the initrd, in the order of `parts`. The boot loader copies no modules.
    pub boot_sizes: [u64; 2],
    pub sources: Vec<Source>,
}

impl BuiltSystem {
    /// `None` when the closure cannot be read, as for a system built elsewhere.
    #[must_use = "only reads the system"]
    pub fn read(context: &Context, flake_dir: &Path, system: &StorePath) -> Option<Self> {
        let args =
            NIX_FEATURES
                .into_iter()
                .chain(["path-info", "--recursive", "--size", system.as_str()]);

        let captured = context
            .run(
                Invocation::new("nix", args, QUERY_TIMEOUT)
                    .cwd(Some(flake_dir))
                    .max_output(MAX_OUTPUT),
            )
            .inspect_err(|error| log::warn!("cannot read the size of {system}: {error}"))
            .ok()
            .filter(drakeflake_exec::Captured::success)?;

        let root = Path::new(system.as_str());
        let size = |part: &str| fs::metadata(root.join(part)).map_or(0, |found| found.len());

        Some(Self {
            closure: sizes(captured.stdout()),
            parts: boot_parts(root),
            boot_sizes: [size("kernel"), size("initrd")],
            sources: container_sources(&root.join(CONTAINERS)),
        })
    }
}

pub(super) fn boot_parts(system: &Path) -> BootParts {
    PARTS.map(|part| {
        let target = fs::read_link(system.join(part)).ok()?;
        target.into_os_string().into_string().ok()
    })
}

/// `nix path-info --size` prints one path and its size on each line.
pub(super) fn sizes(output: &str) -> Vec<(StorePath, u64)> {
    output
        .lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            Some((words.next()?.parse().ok()?, words.next()?.parse().ok()?))
        })
        .collect()
}

fn container_sources(dir: &Path) -> Vec<Source> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };

    let mut sources: Vec<Source> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let path = entry.path();
            let container = path.file_stem()?.to_str()?.to_owned();
            Some((container, fs::read_to_string(&path).ok()?))
        })
        .flat_map(|(container, config)| {
            bind_sources(&config).into_iter().map(move |path| Source {
                container: container.clone(),
                path,
            })
        })
        .collect();

    sources
        .sort_by(|left, right| (&left.container, &left.path).cmp(&(&right.container, &right.path)));
    sources
}

/// The host side of each `--bind=<host>:<container>` in the config of a container. nspawn skips
/// a missing source that starts with `-`.
pub(super) fn bind_sources(config: &str) -> Vec<String> {
    config
        .split(|ch: char| ch.is_whitespace() || ch == '"')
        .filter_map(|word| BINDS.iter().find_map(|flag| word.strip_prefix(flag)))
        .filter_map(|bind| bind.split(':').next())
        .filter(|path| path.starts_with('/'))
        .map(str::to_owned)
        .collect()
}
