//! `colmena apply`: the options of one deploy and the argv built from them.

use core::fmt;

use serde::{Deserialize, Serialize};

use crate::checks::{NodeName, Refused, selector};

/// colmena's own default for `--parallel`, so the flag is left out for it.
pub const DEFAULT_PARALLEL: u32 = 10;
const MAX_NIX_OPTION_VALUE: usize = 4096;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Goal {
    Build,
    Push,
    #[default]
    Switch,
    Boot,
    Test,
    DryActivate,
    /// Only the keys of `deployment.keys`. Nothing is built and the system stays as it is.
    UploadKeys,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuildOnTarget {
    /// Each node's `deployment.buildOnTarget` decides.
    #[default]
    Hive,
    Always,
    Never,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Evaluator {
    #[default]
    Chunked,
    Streaming,
}

/// One `--nix-option <name> <value>`. Both are separate argv items, never read by a shell.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawNixOption", into = "RawNixOption")]
pub struct NixOption {
    name: String,
    value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct RawNixOption {
    name: String,
    value: String,
}

/// What one deploy passes to `colmena apply`. A flag is left out where its value is colmena's default.
#[expect(
    clippy::struct_excessive_bools,
    reason = "one on/off switch per colmena flag, as the settings file spells them"
)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DeployOptions {
    pub goal: Goal,
    /// `0` is no limit.
    pub parallel: u32,
    /// `0` is colmena's `auto`.
    pub eval_node_limit: u32,
    pub build_on_target: BuildOnTarget,
    pub keep_result: bool,
    pub upload_keys: bool,
    /// `--reboot`, passed only with a goal that survives the reboot.
    pub reboot: bool,
    pub substitute: bool,
    pub gzip: bool,
    pub force_replace_unknown_profiles: bool,
    pub evaluator: Evaluator,
    /// Nodes of one wave. `0` deploys every node at once.
    pub wave_size: u32,
    /// The nodes of a wave before all others. Names the deploy does not hold are left out.
    pub canary: Vec<String>,
    /// A node that switches goes back by itself unless it turns out healthy.
    pub safety_timer: bool,
    pub show_trace: bool,
    pub impure: bool,
    pub nix_options: Vec<NixOption>,
}

/// The options of a deploy form that limit each other, as far as the form set them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Choice {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub goal: Option<Goal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reboot: Option<bool>,
}

impl Choice {
    /// What `change` changes besides. A reboot moves a goal it would undo to boot, as colmena does
    /// for `--reboot` without a goal, and such a goal turns the reboot off.
    #[must_use = "only names the changes"]
    pub fn implied_by(self, change: Self) -> Self {
        let undone = |goal: Goal| !goal.survives_reboot();
        let goal = change.reboot == Some(true) && undone(self.goal.unwrap_or_default());
        let reboot = self.reboot == Some(true) && change.goal.is_some_and(undone);

        Self {
            goal: goal.then_some(Goal::Boot),
            reboot: reboot.then_some(false),
        }
    }
}

impl DeployOptions {
    /// The same options without a rollout and a timer, for runs that change no node.
    #[must_use = "the options are only built"]
    pub fn all_at_once(&self) -> Self {
        Self {
            wave_size: 0,
            canary: Vec::new(),
            safety_timer: false,
            ..self.clone()
        }
    }
}

impl Goal {
    /// colmena reboots only after an activation, and only these goals leave the new system as the
    /// boot default, so a reboot with any other goal undoes the deploy or does nothing.
    #[must_use = "only inspects the goal"]
    pub const fn survives_reboot(self) -> bool {
        matches!(self, Self::Switch | Self::Boot)
    }

    /// Builds nothing and always uploads the keys, so no other option of a node applies.
    #[must_use = "only inspects the goal"]
    pub const fn keys_only(self) -> bool {
        matches!(self, Self::UploadKeys)
    }

    /// The word colmena reads as its `[GOAL]`.
    #[must_use = "only names the goal"]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Build => "build",
            Self::Push => "push",
            Self::Switch => "switch",
            Self::Boot => "boot",
            Self::Test => "test",
            Self::DryActivate => "dry-activate",
            Self::UploadKeys => "upload-keys",
        }
    }
}

impl NixOption {
    /// Nix option names are words with dashes. A value is one line that cannot pass for a flag.
    pub fn new(name: &str, value: &str) -> Result<Self, Refused> {
        let name_ok = !name.is_empty()
            && !name.starts_with('-')
            && name
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '-');

        let value_ok = !value.starts_with('-')
            && value.len() <= MAX_NIX_OPTION_VALUE
            && !value.chars().any(char::is_control);

        if name_ok && value_ok {
            Ok(Self {
                name: name.to_owned(),
                value: value.to_owned(),
            })
        } else {
            Err(Refused)
        }
    }

    #[must_use = "only reads the name"]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[must_use = "only reads the value"]
    pub fn value(&self) -> &str {
        &self.value
    }
}

impl TryFrom<RawNixOption> for NixOption {
    type Error = Refused;

    fn try_from(raw: RawNixOption) -> Result<Self, Self::Error> {
        Self::new(&raw.name, &raw.value)
    }
}

impl From<NixOption> for RawNixOption {
    fn from(option: NixOption) -> Self {
        Self {
            name: option.name,
            value: option.value,
        }
    }
}

impl Default for DeployOptions {
    fn default() -> Self {
        Self {
            goal: Goal::default(),
            parallel: DEFAULT_PARALLEL,
            eval_node_limit: 0,
            build_on_target: BuildOnTarget::default(),
            keep_result: false,
            upload_keys: true,
            reboot: false,
            substitute: true,
            gzip: true,
            force_replace_unknown_profiles: false,
            evaluator: Evaluator::default(),
            wave_size: 0,
            canary: Vec::new(),
            safety_timer: false,
            show_trace: false,
            impure: false,
            nix_options: Vec::new(),
        }
    }
}

/// No node was selected. A deploy without `--on` would reach every node of the hive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoNodes;

impl fmt::Display for NoNodes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("no node is selected for the deploy")
    }
}

impl core::error::Error for NoNodes {}

/// The arguments after the colmena program. `--on` always names exactly `nodes`, `--color never`
/// keeps the output free of escapes and `--verbose` makes it plain `<node> | <text>` lines.
pub fn apply_args(nodes: &[NodeName], options: &DeployOptions) -> Result<Vec<String>, NoNodes> {
    if nodes.is_empty() {
        return Err(NoNodes);
    }

    let mut args: Vec<String> = ["--color", "never", "apply", "--verbose"]
        .map(str::to_owned)
        .into();

    let mut flag = |on: bool, name: &str| {
        if on {
            args.push(name.to_owned());
        }
    };

    flag(options.show_trace, "--show-trace");
    flag(options.impure, "--impure");
    flag(options.keep_result, "--keep-result");

    // colmena refuses `--no-keys` together with the goal that only uploads keys.
    flag(
        !options.upload_keys && !options.goal.keys_only(),
        "--no-keys",
    );
    flag(options.reboot && options.goal.survives_reboot(), "--reboot");
    flag(!options.substitute, "--no-substitute");
    flag(!options.gzip, "--no-gzip");
    flag(
        options.force_replace_unknown_profiles,
        "--force-replace-unknown-profiles",
    );

    match options.build_on_target {
        BuildOnTarget::Hive => {}
        BuildOnTarget::Always => args.push("--build-on-target".to_owned()),
        BuildOnTarget::Never => args.push("--no-build-on-target".to_owned()),
    }

    match options.evaluator {
        Evaluator::Chunked => {}
        Evaluator::Streaming => args.extend(["--evaluator".to_owned(), "streaming".to_owned()]),
    }

    if options.parallel != DEFAULT_PARALLEL {
        args.extend(["--parallel".to_owned(), options.parallel.to_string()]);
    }

    if options.eval_node_limit > 0 {
        args.extend([
            "--eval-node-limit".to_owned(),
            options.eval_node_limit.to_string(),
        ]);
    }

    for option in &options.nix_options {
        args.extend([
            "--nix-option".to_owned(),
            option.name.clone(),
            option.value.clone(),
        ]);
    }

    args.extend([
        "--on".to_owned(),
        selector(nodes),
        options.goal.word().to_owned(),
    ]);

    Ok(args)
}

#[cfg(test)]
mod tests;
