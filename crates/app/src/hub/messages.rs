mod errors;

use core::convert::Infallible;
use core::str::FromStr;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use drakeflake_closure::{ClosureError, Keepers, Reach, Timeline};
use drakeflake_exec::ExecError;
use drakeflake_file::SettingName;
use drakeflake_functions::FunctionIndex;
use drakeflake_git::Revision;
use drakeflake_render::{HostName, OptionName, PackageAttr, UserName};
use drakeflake_state::{Customisation, ManagedOption, ManagedState};
use drakeflake_store::{OptionIndex, OptionTree, PackageIndex, ValueSnapshot};
pub use errors::{CommandLookupError, EvalError, LockReadError, ManagedError, UnknownMode};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::ask::Reply;
use super::comparison::{Comparison, ComparisonError};
use super::editor::Location;
use super::entries::EntryList;
use super::ids::{ConsoleSession, HomeEpoch, LoadGeneration, TreeNumber};
use super::operations::{Operation, Outcome};
use super::{cleanup, emulator, generations, history, images, portal, setup};

#[derive(Debug, Clone)]
pub enum OptionsMsg {
    Reset,
    Index(Arc<OptionIndex>),
    IndexError(String),
    Snapshot(Arc<ValueSnapshot>),
    SnapshotError(String),
    Value {
        name: OptionName,
        result: Result<Value, EvalError>,
        generation: LoadGeneration,
    },
    /// The Home Manager user changed: `epoch` tells the answers still in
    /// flight for the previous user apart ([`Self::HomeValue`]).
    HomeReset {
        epoch: HomeEpoch,
    },
    HomeValue {
        name: OptionName,
        result: Result<Value, EvalError>,
        generation: LoadGeneration,
        epoch: HomeEpoch,
    },
    TreeBuilt {
        number: TreeNumber,
        tree: Arc<OptionTree>,
    },
    /// Where the options of `snapshot` are set, found off the GUI thread.
    Located {
        snapshot: Arc<ValueSnapshot>,
        locations: Arc<HashMap<OptionName, Vec<Location>>>,
    },
    Entries {
        parent: OptionName,
        reply: Reply<EntryList, EvalError>,
    },
}

#[derive(Debug)]
pub enum PackagesMsg {
    Details {
        attr: PackageAttr,
        result: Result<Value, EvalError>,
    },
    Reset,
    Index(Arc<PackageIndex>),
    IndexError(String),
    Installed(HashSet<PackageAttr>),
    Sets(Vec<String>),
    Commands {
        command: String,
        result: Result<Vec<PackageAttr>, CommandLookupError>,
    },
    /// The download of the command index ended.
    CommandIndex(Result<(), String>),
    SetIndex {
        set: String,
        result: Result<Arc<PackageIndex>, super::Unanswered<drakeflake_evaluate::EvaluateError>>,
    },
    /// Everyone who can have packages of their own.
    Users(Vec<drakeflake_flake::PackageUser>),
    Problems(Vec<PackageAttr>, Vec<super::package_policy::Problem>),
}

/// What a new load does with the staged changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Staged {
    Keep,
    Drop,
}

#[derive(Debug)]
pub enum ChangesMsg {
    Reset(Staged),
    Managed(Result<ManagedState, ManagedError>),
    Saved(ManagedState),
    /// What the save that was taken back had written.
    TakenBack(ManagedState),
    Pinned(super::pins::Pinned),
    Customised(PackageAttr, Customisation),
    FlakeModules(Vec<drakeflake_state::FlakeModule>),
    InputRemoved(String),
    Checked {
        setting: SettingName,
        input: String,
        result: Result<drakeflake_flake::TypeCheck, EvalError>,
        explained: Option<Box<super::explain::Explained>>,
    },
    Impact(super::impact::ImpactMsg),
    /// Options another page stages together. `None` takes one out of the generated file.
    Options(Vec<(OptionName, Option<ManagedOption>)>),
    /// As a whole or not at all. The recipes hear which.
    Recipe(drakeflake_recipes::Bundle),
}

#[derive(Debug)]
pub struct CheckRequest {
    pub setting: SettingName,
    pub input: String,
    pub nix_value: String,
}

#[derive(Debug, Clone, Default)]
pub struct TargetInfo {
    pub generation: LoadGeneration,
    pub flake: String,
    pub host: HostName,
    pub kind: drakeflake_flake::SystemKind,
    pub hosts: Vec<drakeflake_flake::Host>,
    pub managed_path: Option<PathBuf>,
    pub home_place: super::HomePlace,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum WarningId {
    Output,
    Remote,
    Missing,
    Outside,
    NotImported,
    Untracked,
}

impl WarningId {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Output => "output",
            Self::Remote => "remote",
            Self::Missing => "missing",
            Self::Outside => "outside",
            Self::NotImported => "not-imported",
            Self::Untracked => "untracked",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Warning {
    pub id: WarningId,
    pub text: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Question {
    pub text: String,
    pub password: bool,
    pub core: String,
}

#[derive(Debug)]
pub enum SystemMsg {
    Target(TargetInfo),
    TargetError {
        generation: LoadGeneration,
        flake: String,
        hosts: Vec<drakeflake_flake::Host>,
        error: String,
    },
    Running(Operation),
    Finished {
        outcome: Outcome,
        backup: Option<PathBuf>,
        commit: Option<String>,
    },
    Activities(Vec<String>),
    HomeUsers {
        users: Vec<UserName>,
        selected: Option<UserName>,
        error: Option<String>,
    },
    Warnings(Vec<Warning>),
    /// `None` when no saved setting waits to be applied.
    Unapplied(Option<super::Unapplied>),
    /// The new system runs until then, in seconds since the epoch, unless the user keeps it.
    GuardWaits(i64),
    /// Whether a dialog waits for the password now.
    AsksPassword(bool),
    /// Why a run ended that did not fail.
    Stopped(Stop),
    /// An update moved every input it should.
    LockUpdated,
    CheckUi,
}

/// An end that somebody chose, so it is no failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stop {
    /// The answer to the question of the program was no.
    Declined,
    /// The password was cancelled, wrong or late.
    NoRights,
    /// The new system was not kept.
    WentBack,
}

impl Stop {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Declined => "declined",
            Self::NoRights => "no-rights",
            Self::WentBack => "went-back",
        }
    }
}

#[derive(Debug)]
pub enum ConsoleMsg {
    Lines(Vec<String>),
    /// What the app itself reports as an error, however it is worded.
    Error(String),
    Screen {
        session: ConsoleSession,
        changes: emulator::Changes,
    },
    Prompt(Option<Question>),
    /// `None` when an operation starts, which makes the files in the way of the last one old news.
    HomeConflict(Option<super::HomeConflict>),
    Explain(super::explain::ExplainMsg),
}

#[derive(Debug)]
pub enum ImagesMsg {
    /// Another flake or host is loading.
    Reset,
    Formats(Reply<Vec<String>, images::ImageError>),
    Built {
        format: String,
        host: String,
        file: PathBuf,
        efi: bool,
    },
    Failed {
        format: String,
        host: String,
    },
    Saved,
    NotStarted,
}

#[derive(Debug)]
pub enum GenerationsMsg {
    /// Another flake or host is loading.
    Reset,
    /// The load of a target reads them as well.
    Loaded(generations::Listing),
    Generations(Reply<generations::Listing, Infallible>),
    Usage(Reply<cleanup::Usage, Infallible>),
    Keepers(Reply<(Keepers, Reach), ClosureError>),
    /// A cleanup ran, so sizes read before are wrong.
    StoreChanged,
    Timeline(Reply<Timeline, ClosureError>),
    History(Reply<Vec<history::HistoryEntry>, Infallible>),
    Revisions(Vec<Revision>),
    Compared(Reply<Comparison, ComparisonError>),
    Git(super::gitsync::SyncMsg),
}

#[derive(Debug)]
pub enum InputsMsg {
    Flake(String),
    /// Another host of the same flake.
    Host,
    Lock {
        flake: String,
        result: Result<Vec<drakeflake_flake::lock::LockedInput>, LockReadError>,
    },
    Checks {
        flake: String,
        checks: Vec<(
            drakeflake_flake::lock::LockedInput,
            drakeflake_flake::lock::UpdateCheck,
        )>,
    },
    /// flake.lock changed, even if not every input moved.
    Updated,
    Preview(Reply<super::UpdatePreview, super::PreviewError>),
    Guided(super::guided::GuidedMsg),
    Adding(super::checkup::inputs::AddingMsg),
    Caches(super::caches::CachesMsg),
}

#[derive(Debug)]
pub enum FunctionsMsg {
    Loaded(Arc<FunctionIndex>),
    Missing(Option<PathBuf>),
    Failed(String),
}

pub enum SettingsMsg {
    /// The D-Bus probe blocks, so it runs off the GUI thread.
    GlobalMenu(bool),
}

/// The saved targets differ from what the page shows.
#[derive(Debug)]
pub struct TargetsChanged;

#[derive(Debug)]
pub enum SearchMsg {
    /// Another flake or host is loading.
    Reset,
    /// The best hits, and how many there are.
    Flake(Reply<(usize, Vec<super::FlakeHit>), ExecError>),
}

#[derive(Debug)]
pub enum SetupMsg {
    ImportCheck(setup::ImportCheck),
    Picked(portal::Picked),
    FlakeCandidates(Vec<PathBuf>),
    /// Another flake, host or generated file.
    Reset,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    Save,
    Build,
    Vm,
    Test,
    /// Goes back to the previous system unless the user confirms.
    Guard,
    Switch,
    Boot,
}

impl FromStr for Mode {
    type Err = UnknownMode;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text {
            "save" => Ok(Self::Save),
            "build" => Ok(Self::Build),
            "vm" => Ok(Self::Vm),
            "test" => Ok(Self::Test),
            "guard" => Ok(Self::Guard),
            "switch" => Ok(Self::Switch),
            "boot" => Ok(Self::Boot),
            _ => Err(UnknownMode),
        }
    }
}

impl Mode {
    pub const fn verb(self) -> &'static str {
        match self {
            Self::Save => "save",
            Self::Build => "build",
            Self::Vm => "vm",
            Self::Test => "test",
            Self::Guard => "guard",
            Self::Switch => "switch",
            Self::Boot => "boot",
        }
    }

    pub(super) const fn needs_root(self) -> bool {
        matches!(self, Self::Test | Self::Guard | Self::Switch | Self::Boot)
    }
}

#[cfg(test)]
mod tests;
