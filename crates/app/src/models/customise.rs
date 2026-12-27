mod draft;
pub mod rows;
mod source;

use core::fmt;
use core::time::Duration;
use std::sync::Arc;

use drakeflake_customise::{FoundPatch, TaggedVersion};
use drakeflake_flake::Rebuilds;
use drakeflake_render::PackageAttr;
use drakeflake_state::{ArgumentName, CustomScope, Customisation};
use qtbridge::qobject;
use rows::ArgumentRow;
use serde_json::{Value, json};

use crate::hub::customise::{Loaded, PatchOrigin, Standings};
use crate::hub::{Hub, Request, Ticket, customise};
use crate::models::count_i32;
use crate::models::vec_model::{handle_all, vec_list_model};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Job {
    Load,
    Check,
    /// The check that comes before staging.
    Stage,
    Patch,
    Versions,
    Source,
}

/// One package at a time, with changes that are not staged yet.
#[derive(Default)]
pub struct CustomiseModel {
    hub: Arc<Hub>,
    attr: PackageAttr,
    loaded: Option<Box<Loaded>>,
    draft: Customisation,
    /// What the changes list and the generated file hold.
    staged: Customisation,
    query: String,
    show_all: bool,
    rows: Vec<ArgumentRow>,
    request: Request<Job>,
    /// The argument the error is about.
    culprit: Option<ArgumentName>,
    /// The present changes evaluate.
    checked: bool,
    rebuilds: Option<Rebuilds>,
    /// Downloaded or read, and shown before it is taken.
    patch: Option<FoundPatch>,
    /// The pull request of nixpkgs that was refused as a patch. 0 for none.
    recipe: u32,
    versions: Vec<TaggedVersion>,
    /// The size of the source that was downloaded last.
    bytes: Option<u64>,
    /// The time of the last build on this machine.
    took: Option<Duration>,
    standings: Standings,
    revision: i32,
}

impl fmt::Display for Job {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Load => "load",
            Self::Check => "check",
            Self::Stage => "stage",
            Self::Patch => "patch",
            Self::Versions => "versions",
            Self::Source => "source",
        })
    }
}

vec_list_model!(CustomiseModel, ArgumentRow, rows, notify = state_changed);

impl CustomiseModel {
    pub fn new(hub: Arc<Hub>) -> Self {
        Self {
            hub,
            ..Self::default()
        }
    }

    fn start(&mut self, job: Job, ask: impl FnOnce(&Arc<Hub>) -> Ticket) {
        if !self.request.is_running() {
            self.clear_error();
            self.request.ask(job, ask(&self.hub));
        }
    }
}

#[qobject(Base = QListModel)]
impl CustomiseModel {
    qproperty!("count", Read = row_count, Notify = state_changed);
    qproperty!("attr", Read = attr, Notify = state_changed);
    qproperty!("job", Read = job, Notify = state_changed);
    qproperty!("error", Read = error, Notify = state_changed);
    qproperty!("culprit", Read = culprit, Notify = state_changed);
    qproperty!("checked", Read = checked, Notify = state_changed);
    qproperty!("rebuilds", Read = rebuilds, Notify = state_changed);
    qproperty!("info", Read = info, Notify = state_changed);
    qproperty!("draft", Read = draft, Notify = state_changed);
    qproperty!("changed", Read = changed, Notify = state_changed);
    qproperty!("unstaged", Read = unstaged, Notify = state_changed);
    qproperty!("patch", Read = patch, Notify = state_changed);
    qproperty!("vanished", Read = vanished, Notify = state_changed);
    qproperty!("versions", Read = versions, Notify = state_changed);
    qproperty!("recipe", Read = recipe, Notify = state_changed);
    qproperty!("revision", Read = revision, Notify = state_changed);

    pub fn row_count(&self) -> i32 {
        count_i32(self.rows.len())
    }

    pub fn attr(&self) -> String {
        self.attr.to_string()
    }

    pub fn job(&self) -> String {
        self.request
            .job()
            .map_or_else(String::new, |job| job.to_string())
    }

    pub fn error(&self) -> String {
        self.request.error()
    }

    pub fn culprit(&self) -> String {
        self.culprit
            .as_ref()
            .map_or_else(String::new, ToString::to_string)
    }

    pub const fn checked(&self) -> bool {
        self.checked
    }

    pub fn rebuilds(&self) -> Value {
        self.rebuilds.map_or(
            Value::Null,
            |found| json!({"packages": found.packages, "rebuilt": found.rebuilt}),
        )
    }

    pub fn info(&self) -> Value {
        self.package_value()
    }

    pub fn draft(&self) -> Value {
        self.draft_value()
    }

    pub fn changed(&self) -> bool {
        self.draft != self.staged
    }

    // For `open` to take back. Empty without a change.
    pub fn unstaged(&self) -> String {
        self.unstaged_text()
    }

    pub fn patch(&self) -> Value {
        self.patch_value()
    }

    pub fn vanished(&self) -> Value {
        json!(self.standings.vanished)
    }

    pub fn versions(&self) -> Value {
        json!(self.versions)
    }

    pub const fn recipe(&self) -> i32 {
        self.recipe.cast_signed()
    }

    pub const fn revision(&self) -> i32 {
        self.revision
    }

    #[qsignal]
    fn state_changed(&mut self);

    #[qslot]
    pub fn drain(&mut self) {
        let messages = self.hub.mail().customise.take();

        if handle_all(self, messages, Self::handle) {
            self.refresh();
        }
    }

    /// `everywhere` is the scope of a package that is not customised yet. `kept` is what `unstaged` gave.
    #[qslot]
    pub fn open(&mut self, attr: String, everywhere: bool, kept: String) {
        self.close();
        self.attr = attr.into();
        self.staged = self.saved(everywhere);
        self.draft = serde_json::from_str(&kept).unwrap_or_else(|_| self.staged.clone());
        let wanted = self.attr.clone();
        self.start(Job::Load, |hub| customise::load(hub, wanted));
        self.refresh();
    }

    #[qslot]
    pub fn close(&mut self) {
        self.request.reset();
        self.clear_error();
        self.attr = PackageAttr::default();
        self.loaded = None;
        self.patch = None;
        self.versions.clear();
        self.took = None;
        self.bytes = None;
        self.rebuilds = None;
        self.checked = false;
        self.query.clear();
        self.show_all = false;
        self.refresh();
    }

    #[qslot]
    pub fn search(&mut self, query: String) {
        self.query = query.trim().to_lowercase();
        self.refresh();
    }

    #[qslot]
    pub fn set_show_all(&mut self, all: bool) {
        self.show_all = all;
        self.refresh();
    }

    /// Everything the dialog of one argument shows.
    #[qslot]
    pub fn argument(&self, name: String) -> Value {
        self.argument_value(&name)
    }

    /// `kind` is that of `Argument`, for example `switch` or `package`. Returns the reason of a refusal.
    #[qslot]
    pub fn set_argument(&mut self, name: String, kind: String, value: Value) -> String {
        self.change_argument(&name, &kind, value)
    }

    #[qslot]
    pub fn reset_argument(&mut self, name: String) {
        self.edit(|draft| draft.arguments.retain(|known, _| known.as_str() != name));
    }

    #[qslot]
    pub fn set_everywhere(&mut self, everywhere: bool) {
        self.edit(|draft| {
            draft.scope = if everywhere {
                CustomScope::Overlay
            } else {
                CustomScope::Package
            };
        });
    }

    #[qslot]
    pub fn set_skip_tests(&mut self, skip: bool) {
        self.edit(|draft| draft.skip_tests = skip);
    }

    /// `name` is that of the attribute, for example `cmakeFlags`. Each line is one entry.
    #[qslot]
    pub fn set_extra(&mut self, name: String, lines: String) -> String {
        self.change_extra(&name, &lines)
    }

    #[qslot]
    pub fn read_patch(&mut self, path: String) {
        self.fetch(PatchOrigin::File(path.into()));
    }

    #[qslot]
    pub fn download_patch(&mut self, url: String) {
        self.fetch(PatchOrigin::Address(url));
    }

    #[qslot]
    pub fn take_patch(&mut self) {
        if let Some(found) = self.patch.take() {
            self.edit(|draft| draft::add_patch(draft, found.patch));
        }
    }

    #[qslot]
    pub fn drop_patch(&mut self) {
        self.patch = None;
        self.refresh();
    }

    #[qslot]
    pub fn remove_patch(&mut self, name: String) {
        self.edit(|draft| draft.patches.retain(|patch| patch.name.as_str() != name));
    }

    /// `name` is that of a patch nixpkgs adds.
    #[qslot]
    pub fn keep_patch(&mut self, name: String, keep: bool) {
        self.edit(|draft| {
            if keep {
                draft.dropped_patches.remove(&name);
            } else {
                draft.dropped_patches.insert(name);
            }
        });
    }

    #[qslot]
    pub fn find_versions(&mut self) {
        self.ask_source(Job::Versions, String::new());
    }

    /// `at` is a tag or a full commit hash.
    #[qslot]
    pub fn fetch_version(&mut self, at: String) {
        self.ask_source(Job::Source, at);
    }

    #[qslot]
    pub fn drop_version(&mut self) {
        self.edit(|draft| draft.source = None);
    }

    /// The packages whose version nixpkgs has by now.
    #[qslot]
    pub fn caught_up(&self) -> Value {
        self.caught_up_value()
    }

    #[qslot]
    pub fn use_nixpkgs_version(&self, attr: String) {
        self.stage_nixpkgs_version(&attr.into());
    }

    #[qslot]
    pub fn check(&mut self) {
        self.check_as(Job::Check);
    }

    /// Without a change left there is nothing to check.
    #[qslot]
    pub fn stage(&mut self) {
        if self.checked || self.draft.is_empty() {
            self.stage_draft();
            self.refresh();
        } else {
            self.check_as(Job::Stage);
        }
    }

    /// Back to the package as nixpkgs builds it.
    #[qslot]
    pub fn remove(&mut self) {
        self.edit(|draft| {
            *draft = Customisation {
                scope: draft.scope,
                ..Customisation::default()
            };
        });
        self.stage_draft();
        self.refresh();
    }

    #[qslot]
    pub fn test_build(&mut self) {
        self.clear_error();

        if let Err(error) = customise::test_build(&self.hub, self.attr.clone(), self.draft.clone())
        {
            self.request.fail(Job::Check, &error);
        }

        self.refresh();
    }

    #[qslot]
    pub fn cancel(&mut self) {
        self.request.cancel();
        self.refresh();
    }

    #[qslot]
    pub fn dismiss(&mut self) {
        self.clear_error();
        self.refresh();
    }
}

#[cfg(test)]
mod tests;
