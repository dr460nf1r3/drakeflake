use drakeflake_customise::{FetchedSource, FoundPatch, PatchError, SourceError, builds_for_hours};
use drakeflake_render::PackageAttr;
use drakeflake_state::{CustomScope, Customisation, SourceRef, Upstream};
use serde_json::{Map, Value, json};

use super::{CustomiseModel, Job};
use crate::hub::customise::{Loaded, PatchOrigin};
use crate::hub::{Reply, Unanswered, customise};

impl CustomiseModel {
    pub(super) fn found_source(&mut self, reply: Reply<FetchedSource, SourceError>) {
        if let Some(found) = self.request.answer(reply) {
            self.edit(|draft| draft.source = Some(found.change));
            self.bytes = found.bytes;
        }
    }

    pub(super) fn fetch(&mut self, origin: PatchOrigin) {
        self.patch = None;
        self.start(Job::Patch, |hub| customise::fetch_patch(hub, origin));
        self.refresh();
    }

    pub(super) fn found_patch(&mut self, reply: Reply<FoundPatch, PatchError>) {
        match self.request.settle(reply) {
            Some((_, Ok(found))) => self.patch = Some(found),
            Some((job, Err(error))) => {
                if let Unanswered::Failed(PatchError::Recipe(number)) = &error {
                    self.recipe = *number;
                }

                self.request.fail(job, &error);
            }
            None => {}
        }
    }

    /// Asks only for a package whose source can change.
    pub(super) fn ask_source(&mut self, job: Job, typed: String) {
        let present = self
            .loaded
            .as_ref()
            .filter(|loaded| loaded.package.refusal.is_none())
            .and_then(|loaded| loaded.package.present.clone());

        if let Some(present) = present {
            self.start(job, |hub| {
                if job == Job::Versions {
                    customise::find_versions(hub, present)
                } else {
                    customise::fetch_source(hub, present, typed)
                }
            });
        }

        self.refresh();
    }

    pub(super) fn upstream_value(&self, loaded: &Loaded) -> Value {
        let package = &loaded.package;
        let present = package.present.as_ref();

        json!({
            "repo": present.map(|present| &present.repo),
            "at": present.map(|present| &present.at),
            "refusal": package.refusal,
            "patches": package.patches,
            "slow": builds_for_hours(&self.attr),
            "took": self.took.map(|took| took.as_secs()),
        })
    }

    pub(super) fn source_value(&self) -> Value {
        self.draft.source.as_ref().map_or(Value::Null, |source| {
            let Upstream::Github { repo, at } = &source.from;

            json!({
                "version": source.version,
                "repo": repo,
                "at": at.as_str(),
                "commit": matches!(at, SourceRef::Commit(_)),
                "address": source.from.archive(),
                "hash": source.hash,
                "bytes": self.bytes,
            })
        })
    }

    pub(super) fn patch_value(&self) -> Value {
        let Some(FoundPatch { patch, pull }) = &self.patch else {
            return Value::Null;
        };

        let own = self
            .loaded
            .as_ref()
            .and_then(|loaded| loaded.package.present.as_ref());

        let pull = pull.as_ref().map(|pull| {
            json!({
                "repo": pull.repo,
                "number": pull.number,
                "title": pull.title,
                "state": pull.state.key(),
                "foreign": own.is_some_and(|own| !own.repo.is(&pull.repo)),
            })
        });

        json!({"name": patch.name, "text": patch.text, "pull": pull})
    }

    /// Without the packages whose version is staged to go away.
    pub(super) fn caught_up_value(&self) -> Value {
        let plan = self.hub.staged_plan();
        let own = |attr: &PackageAttr| Some(&plan.customised.get(attr)?.source.as_ref()?.version);

        let shown: Map<String, Value> = self
            .standings
            .caught_up
            .iter()
            .filter_map(|(attr, nixpkgs)| {
                let versions = json!({"own": own(attr)?, "nixpkgs": nixpkgs});
                Some((attr.to_string(), versions))
            })
            .collect();

        shown.into()
    }

    /// The other changes of the package stay. The dropped patches belong to the version that goes.
    pub(super) fn stage_nixpkgs_version(&self, attr: &PackageAttr) {
        if let Some(custom) = self.hub.staged_plan().customised.get(attr) {
            let plain = Customisation {
                source: None,
                dropped_patches: [].into(),
                ..custom.clone()
            };

            self.send(attr, plain);
        }
    }

    /// What the changes list and the generated file hold about the open package.
    pub(super) fn saved(&self, everywhere: bool) -> Customisation {
        let known = self.hub.staged_plan().customised.get(&self.attr).cloned();

        known.unwrap_or_else(|| Customisation {
            scope: if everywhere && self.hub.capabilities().whole_system() {
                CustomScope::Overlay
            } else {
                CustomScope::Package
            },
            ..Customisation::default()
        })
    }
}
