//! A deploy whose nodes have different options. colmena's flags act on every node of a run, so
//! the nodes with equal options form one `colmena apply` each.

use crate::checks::NodeName;
use crate::deploy::{BuildOnTarget, DeployOptions, Goal, NoNodes, apply_args};

/// The options of `colmena apply` that act on each node on its own.
#[expect(
    clippy::struct_excessive_bools,
    reason = "one on/off switch per colmena flag, as the deploy options spell them"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeOptions {
    pub goal: Goal,
    pub build_on_target: BuildOnTarget,
    pub upload_keys: bool,
    pub reboot: bool,
    pub substitute: bool,
    pub gzip: bool,
    pub force_replace_unknown_profiles: bool,
}

/// One `colmena apply` of a deploy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplyRun {
    pub options: NodeOptions,
    pub nodes: Vec<NodeName>,
    pub args: Vec<String>,
    /// Counts from 0. A wave starts only once the one before it is healthy.
    pub wave: usize,
    pub activation: Activation,
}

/// Who activates the new system of a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Activation {
    Colmena,
    /// `args` only copy the system and test it dry. The keys go up next, then the safety timer
    /// activates it.
    SafetyTimer {
        keys: Option<Vec<String>>,
    },
}

impl From<&DeployOptions> for NodeOptions {
    fn from(options: &DeployOptions) -> Self {
        Self {
            goal: options.goal,
            build_on_target: options.build_on_target,
            upload_keys: options.upload_keys,
            reboot: options.reboot,
            substitute: options.substitute,
            gzip: options.gzip,
            force_replace_unknown_profiles: options.force_replace_unknown_profiles,
        }
    }
}

impl NodeOptions {
    /// `run_wide` with these options in place of its own.
    #[must_use = "the options are only built"]
    pub fn over(self, run_wide: &DeployOptions) -> DeployOptions {
        DeployOptions {
            goal: self.goal,
            build_on_target: self.build_on_target,
            upload_keys: self.upload_keys,
            reboot: self.reboot,
            substitute: self.substitute,
            gzip: self.gzip,
            force_replace_unknown_profiles: self.force_replace_unknown_profiles,
            ..run_wide.clone()
        }
    }

    /// What colmena does with these options. A reboot needs a goal that survives it, and keys
    /// only always uploads the keys, so two nodes that differ only there share a run.
    #[must_use = "the options are only built"]
    pub const fn effective(self) -> Self {
        Self {
            reboot: self.reboot && self.goal.survives_reboot(),
            upload_keys: self.upload_keys || matches!(self.goal, Goal::UploadKeys),
            ..self
        }
    }

    /// The goals after which the node runs the new system: at once, or after the reboot colmena
    /// waited for.
    #[must_use = "only inspects the options"]
    pub const fn runs_new_system(self) -> bool {
        match self.goal {
            Goal::Switch | Goal::Test => true,
            Goal::Boot => self.reboot,
            Goal::Build | Goal::Push | Goal::DryActivate | Goal::UploadKeys => false,
        }
    }
}

/// The runs of a deploy in the order they start.
///
/// Wave by wave, and in each wave the runs built on this machine first, then by the name of their
/// first node. The per-node fields of `run_wide` are replaced per run.
pub fn apply_runs(
    nodes: &[(NodeName, NodeOptions)],
    run_wide: &DeployOptions,
) -> Result<Vec<ApplyRun>, NoNodes> {
    if nodes.is_empty() {
        return Err(NoNodes);
    }

    waves(nodes, run_wide)
        .into_iter()
        .enumerate()
        .flat_map(|(wave, nodes)| {
            grouped(nodes)
                .into_iter()
                .map(move |(options, names)| apply_run(options, names, wave, run_wide))
        })
        .collect()
}

/// The canary nodes, then the others in their order, `wave_size` at a time.
fn waves<'a>(
    nodes: &'a [(NodeName, NodeOptions)],
    run_wide: &DeployOptions,
) -> Vec<Vec<&'a (NodeName, NodeOptions)>> {
    let (canary, others): (Vec<_>, Vec<_>) = nodes
        .iter()
        .partition(|(name, _)| run_wide.canary.iter().any(|first| first == name.as_str()));

    let size = usize::try_from(run_wide.wave_size)
        .ok()
        .filter(|size| *size > 0)
        .unwrap_or(nodes.len());

    core::iter::once(canary)
        .chain(others.chunks(size).map(<[_]>::to_vec))
        .filter(|wave| !wave.is_empty())
        .collect()
}

fn grouped(nodes: Vec<&(NodeName, NodeOptions)>) -> Vec<(NodeOptions, Vec<NodeName>)> {
    let mut groups: Vec<(NodeOptions, Vec<NodeName>)> = Vec::new();

    for (name, options) in nodes {
        let options = options.effective();

        match groups.iter_mut().find(|(group, _)| *group == options) {
            Some((_, names)) => names.push(name.clone()),
            None => groups.push((options, vec![name.clone()])),
        }
    }

    groups.sort_by(|(left, left_names), (right, right_names)| {
        let may_build_on_node =
            |options: &NodeOptions| options.build_on_target != BuildOnTarget::Never;

        may_build_on_node(left)
            .cmp(&may_build_on_node(right))
            .then_with(|| left_names.first().cmp(&right_names.first()))
    });

    groups
}

fn apply_run(
    options: NodeOptions,
    nodes: Vec<NodeName>,
    wave: usize,
    run_wide: &DeployOptions,
) -> Result<ApplyRun, NoNodes> {
    let whole = options.over(run_wide);
    let guarded = run_wide.safety_timer && options.goal == Goal::Switch && !options.reboot;

    let (args, activation) = if guarded {
        let copy = DeployOptions {
            goal: Goal::DryActivate,
            upload_keys: false,
            ..whole.clone()
        };

        let upload = DeployOptions {
            goal: Goal::UploadKeys,
            ..whole
        };

        let keys = options
            .upload_keys
            .then(|| apply_args(&nodes, &upload))
            .transpose()?;

        (apply_args(&nodes, &copy)?, Activation::SafetyTimer { keys })
    } else {
        (apply_args(&nodes, &whole)?, Activation::Colmena)
    };

    Ok(ApplyRun {
        options,
        nodes,
        args,
        wave,
        activation,
    })
}

#[cfg(test)]
mod tests;
