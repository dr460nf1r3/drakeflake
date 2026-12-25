mod draft;
mod rows;

use core::fmt;
use std::sync::Arc;

use drakeflake_exec::CancelToken;
use drakeflake_flake::Rebuilds;
use drakeflake_render::PackageAttr;
use drakeflake_state::{ArgumentName, CustomScope, Customisation, Patch};
use qtbridge::qobject;
use rows::ArgumentRow;
use serde_json::{Value, json};

use crate::hub::customise::{Loaded, PatchOrigin, Vanished};
use crate::hub::{ChangesMsg, CustomiseNumber, Hub};
use crate::models::count_i32;
use crate::models::vec_model::{handle_all, vec_list_model};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Job {
    #[default]
    None,
    Load,
    Check,
    /// The check that comes before staging.
    Stage,
    Patch,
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
    job: Job,
    /// That of `job`, or of the last one.
    number: CustomiseNumber,
    token: Option<CancelToken>,
    error: String,
    /// The argument `error` is about.
    culprit: Option<ArgumentName>,
    /// The present changes evaluate.
    checked: bool,
    rebuilds: Option<Rebuilds>,
    /// Downloaded or read, and shown before it is taken.
    patch: Option<Patch>,
    vanished: Vanished,
    revision: i32,
}

impl fmt::Display for Job {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::None => "",
            Self::Load => "load",
            Self::Check => "check",
            Self::Stage => "stage",
            Self::Patch => "patch",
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

    fn start(&mut self, job: Job, begin: impl FnOnce(&Arc<Hub>, CustomiseNumber) -> CancelToken) {
        if self.job == Job::None {
            self.clear_error();
            self.number = self.number.next();
            self.token = Some(begin(&self.hub, self.number));
            self.job = job;
        }
    }

    fn fetch(&mut self, origin: PatchOrigin) {
        self.patch = None;
        self.start(Job::Patch, |hub, number| hub.fetch_patch(number, origin));
        self.refresh();
    }

    fn end(&mut self) -> Job {
        self.token = None;
        core::mem::take(&mut self.job)
    }

    fn stop(&mut self) {
        if let Some(token) = self.token.take() {
            token.cancel();
        }

        self.job = Job::None;
    }

    fn clear_error(&mut self) {
        self.error.clear();
        self.culprit = None;
    }

    fn check_as(&mut self, job: Job) {
        let (attr, draft) = (self.attr.clone(), self.draft.clone());
        self.rebuilds = None;
        self.start(job, |hub, number| hub.check_customised(number, attr, draft));
        self.refresh();
    }

    fn stage_draft(&mut self) {
        self.staged = self.draft.clone();
        self.hub.mail().changes.post(ChangesMsg::Customised(
            self.attr.clone(),
            self.draft.clone(),
        ));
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

    pub fn row_count(&self) -> i32 {
        count_i32(self.rows.len())
    }

    pub fn attr(&self) -> String {
        self.attr.to_string()
    }

    pub fn job(&self) -> String {
        self.job.to_string()
    }

    pub fn error(&self) -> String {
        self.error.clone()
    }

    pub fn culprit(&self) -> String {
        self.culprit
            .as_ref()
            .map(ToString::to_string)
            .unwrap_or_default()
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
        self.patch.as_ref().map_or(
            Value::Null,
            |patch| json!({"name": patch.name, "text": patch.text}),
        )
    }

    pub fn vanished(&self) -> Value {
        json!(self.vanished)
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
        self.staged = self
            .hub
            .staged_plan()
            .customised
            .get(&self.attr)
            .cloned()
            .unwrap_or_else(|| Customisation {
                scope: if everywhere {
                    CustomScope::Overlay
                } else {
                    CustomScope::Package
                },
                ..Customisation::default()
            });

        self.draft = serde_json::from_str(&kept).unwrap_or_else(|_| self.staged.clone());
        let wanted = self.attr.clone();
        self.start(Job::Load, |hub, number| hub.load_customise(number, wanted));
        self.refresh();
    }

    #[qslot]
    pub fn close(&mut self) {
        self.stop();
        self.clear_error();
        self.attr = PackageAttr::default();
        self.loaded = None;
        self.patch = None;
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
        if let Some(patch) = self.patch.take() {
            self.edit(|draft| draft::add_patch(draft, patch));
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

        if let Err(error) = self
            .hub
            .test_customised(self.attr.clone(), self.draft.clone())
        {
            self.error = error.to_string();
        }

        self.refresh();
    }

    #[qslot]
    pub fn cancel(&mut self) {
        self.stop();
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
