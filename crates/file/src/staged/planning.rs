use std::collections::btree_map::Entry;

use drakeflake_plan::ManagedState;

use super::change::{ModuleChange, OptionChange, PackageChange, SettingName};
use super::changes::{CheckNeeded, StagedChanges, check_key};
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

        for (path, staged) in &self.modules {
            match staged {
                ModuleChange::Add => plan.modules.insert(path.clone()),
                ModuleChange::Remove => plan.modules.remove(path),
            };
        }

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
                managed.packages.contains(attr) || managed.pinned.contains_key(attr)
            }
            PackageChange::Take(package) => managed.pinned.get(attr) != Some(package),
        });

        self.modules.retain(|path, staged| match staged {
            ModuleChange::Add => !managed.modules.contains(path),
            ModuleChange::Remove => managed.modules.contains(path),
        });

        let planned = self.plan(managed).sources;
        self.sources.retain(|origin, pin| {
            planned.contains_key(origin) && managed.sources.get(origin) != Some(pin)
        });

        self.specialisations.retain(|name, staged| {
            staged.normalize(managed.of(Some(name)));
            !staged.is_empty()
        });
    }

    pub fn merge(
        &mut self,
        restored: Self,
        managed: &ManagedState,
    ) -> Vec<(SettingName, CheckNeeded)> {
        let mut checks = Vec::new();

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

        for (attr, staged) in restored.packages {
            self.packages.entry(attr).or_insert(staged);
        }

        for (path, staged) in restored.modules {
            self.modules.entry(path).or_insert(staged);
        }

        for (origin, pin) in restored.sources {
            self.sources.entry(origin).or_insert(pin);
        }

        for (name, staged) in restored.specialisations {
            let inner = self
                .of_mut(Some(&name))
                .merge(staged, managed.of(Some(&name)));

            checks.extend(inner.into_iter().map(|(setting, needed)| {
                let setting = SettingName {
                    specialisation: Some(name.clone()),
                    ..setting
                };

                (setting, needed)
            }));
        }

        // Restored values may equal what the file holds now after an external edit or a reload.
        self.normalize(managed);

        checks
    }
}
