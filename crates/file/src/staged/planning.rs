use std::collections::btree_map::Entry;

use drakeflake_state::ManagedState;

use super::change::{OptionChange, PackageChange, SettingName};
use super::changes::{CheckNeeded, StagedChanges, check_key};
use super::customised::{installs, uninstall};
use super::more_packages::{keep_entries, merge_entries, plan_entries};
use crate::ManagedOptionExt as _;

impl StagedChanges {
    #[must_use = "only builds the planned state"]
    pub fn plan(&self, managed: &ManagedState) -> ManagedState {
        let mut plan = managed.clone();

        for (name, staged) in &self.options {
            match staged {
                OptionChange::Set(option) => {
                    plan.options.insert(name.clone(), option.clone());
                }
                OptionChange::Reset => {
                    plan.options.remove(name);
                }
            }
        }

        for (attr, staged) in &self.packages {
            uninstall(&mut plan, attr);

            match staged {
                PackageChange::Add => {
                    plan.pinned.remove(attr);
                    plan.packages.insert(attr.clone());
                }
                PackageChange::Remove => {
                    plan.pinned.remove(attr);
                    plan.packages.remove(attr);
                }
                PackageChange::Take(package) => {
                    plan.packages.remove(attr);
                    plan.pinned.insert(attr.clone(), package.clone());
                }
            }
        }

        self.plan_more(&mut plan);
        self.plan_customised(&mut plan);

        plan_entries(&self.modules, &mut plan.modules);
        plan_entries(&self.flake_modules, &mut plan.flake_modules);

        let mut sources = core::mem::take(&mut plan.sources);
        sources.extend(self.sources.clone());
        sources.retain(|origin, _| plan.uses(origin));
        plan.sources = sources;

        for (name, staged) in &self.specialisations {
            let inner = staged.plan(managed.of(Some(name)));

            if inner.is_empty() {
                plan.specialisations.remove(name);
            } else {
                plan.specialisations.insert(name.clone(), inner);
            }
        }

        plan
    }

    pub fn normalize(&mut self, managed: &ManagedState) {
        self.options.retain(|name, staged| match staged {
            OptionChange::Set(option) => managed.options.get(name) != Some(option),
            OptionChange::Reset => managed.options.contains_key(name),
        });

        self.packages.retain(|attr, staged| match staged {
            PackageChange::Add => !managed.packages.contains(attr),
            PackageChange::Remove => {
                managed.packages.contains(attr)
                    || managed.pinned.contains_key(attr)
                    || installs(managed, attr)
            }
            PackageChange::Take(package) => managed.pinned.get(attr) != Some(package),
        });

        keep_entries(&mut self.modules, &managed.modules);
        keep_entries(&mut self.flake_modules, &managed.flake_modules);
        self.normalize_customised(managed);

        let planned = self.plan(managed).sources;
        self.sources.retain(|origin, pin| {
            planned.contains_key(origin) && managed.sources.get(origin) != Some(pin)
        });

        self.normalize_more(managed);

        self.specialisations.retain(|name, staged| {
            staged.normalize(managed.of(Some(name)));
            !staged.is_empty()
        });
    }

    /// Restored values may equal what the file holds by now, so normalise once the file is read.
    pub fn merge(&mut self, mut restored: Self) -> Vec<(SettingName, CheckNeeded)> {
        let mut checks = Vec::new();
        self.merge_more(&mut restored);

        for (name, staged) in restored.options {
            let Entry::Vacant(slot) = self.options.entry(name.clone()) else {
                continue;
            };

            if let OptionChange::Set(option) = &staged {
                let nix_value = option
                    .check_source()
                    .inspect_err(|error| {
                        log::warn!("restored value of {name} cannot be rendered: {error}");
                    })
                    .ok();

                checks.push((
                    name.into(),
                    CheckNeeded {
                        key: check_key(option),
                        nix_value,
                    },
                ));
            }

            slot.insert(staged);
        }

        // Before the packages, because only one staged since the restart decides over this.
        for (attr, staged) in restored.customised {
            if !self.packages.contains_key(&attr) {
                self.customised.entry(attr).or_insert(staged);
            }
        }

        for (attr, staged) in restored.packages {
            self.packages.entry(attr).or_insert(staged);
        }

        merge_entries(&mut self.modules, restored.modules);
        merge_entries(&mut self.flake_modules, restored.flake_modules);

        for (origin, pin) in restored.sources {
            self.sources.entry(origin).or_insert(pin);
        }

        for (name, staged) in restored.specialisations {
            let inner = self.of_mut(Some(&name)).merge(staged);

            checks.extend(inner.into_iter().map(|(setting, needed)| {
                let setting = SettingName {
                    specialisation: Some(name.clone()),
                    ..setting
                };

                (setting, needed)
            }));
        }

        checks
    }
}
