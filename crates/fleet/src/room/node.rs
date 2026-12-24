use core::time::Duration;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use drakeflake_exec::Context;

use super::{BootParts, PARTS};
use crate::checks::{NodeName, StorePath, selector};
use crate::colmena::{Colmena, failure};
use crate::error::FleetError;
use crate::exec::{Exec, exec_args, node_lines};
use crate::quote::remote_command;
use crate::status::{clean, sections};

/// Sent through `sh -c` as one quoted word, with the paths to look for as its arguments.
const ROOM_SCRIPT: &str = include_str!("../script/room.sh");
/// `$0` of the script, which `sh -c` needs before the arguments.
const SCRIPT_NAME: &str = "drakeflake";
const MAX_OUTPUT: usize = 16 * 1024 * 1024;
const KIB: u64 = 1024;

#[derive(Debug, Clone, Copy)]
pub struct RoomRequest<'a> {
    pub flake_dir: &'a Path,
    pub nodes: &'a [NodeName],
    /// Every node looks for all of them, since one command goes to every node.
    pub sources: &'a BTreeSet<String>,
    pub timeout: Duration,
    pub ssh_config: Option<&'a Path>,
}

/// What a node has before the deploy.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NodeRoom {
    pub nix_free: Option<u64>,
    pub boot_free: Option<u64>,
    pub booted: BootParts,
    pub running: BootParts,
    pub closure: BTreeSet<StorePath>,
    pub missing: Vec<String>,
}

impl Colmena {
    /// Reads every node at once. A node that does not answer is left out.
    pub fn room(
        &self,
        context: &Context,
        request: &RoomRequest<'_>,
    ) -> Result<BTreeMap<String, NodeRoom>, FleetError> {
        let script = ["sh", "-c", ROOM_SCRIPT, SCRIPT_NAME];
        let command = remote_command(
            script
                .into_iter()
                .chain(request.sources.iter().map(String::as_str)),
        );

        let args = exec_args(&selector(request.nodes), &command);
        let exec = Exec {
            flake_dir: request.flake_dir,
            timeout: request.timeout,
            ssh_config: request.ssh_config,
            max_output: MAX_OUTPUT,
        };

        let captured = context
            .run(self.exec(&args, &exec))
            .map_err(FleetError::Run)?;

        let found: BTreeMap<String, NodeRoom> = request
            .nodes
            .iter()
            .filter_map(|name| {
                let said = node_lines(name.as_str(), captured.stderr().lines());
                Some((name.as_str().to_owned(), NodeRoom::from_lines(said)?))
            })
            .collect();

        if found.is_empty() && !captured.success() {
            return Err(failure(&captured));
        }

        Ok(found)
    }
}

impl NodeRoom {
    /// `None` when the output was cut, since a short closure would look like missing space.
    pub fn from_lines<'a>(output: impl IntoIterator<Item = &'a str>) -> Option<Self> {
        let sections = sections(output);

        if !sections.contains_key("end") {
            return None;
        }

        let lines = |name: &str| sections.get(name).map_or(&[][..], Vec::as_slice);
        let parts = |prefix: &str| {
            PARTS.map(|part| clean(lines(&format!("{prefix}-{part}")).first().copied()?))
        };

        Some(Self {
            nix_free: free(lines("nix")),
            boot_free: free(lines("boot")),
            booted: parts("booted"),
            running: parts("current"),
            closure: lines("closure")
                .iter()
                .filter_map(|line| line.trim().parse().ok())
                .collect(),
            missing: lines("missing")
                .iter()
                .map(|line| (*line).to_owned())
                .collect(),
        })
    }
}

/// The free bytes from `df -P` of one path.
fn free(lines: &[&str]) -> Option<u64> {
    let kib: u64 = lines.get(1)?.split_whitespace().nth(3)?.parse().ok()?;
    kib.checked_mul(KIB)
}
