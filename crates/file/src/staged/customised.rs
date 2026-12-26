use std::collections::BTreeMap;

use drakeflake_render::PackageAttr;
use drakeflake_state::{CustomScope, Customisation, ManagedState};

use super::change::{CustomChange, PackageChange};
use super::changes::StagedChanges;
use super::settings::StageError;
use crate::render::{PatchText, customised};

impl StagedChanges {
    #[must_use = "only reads the state"]
    pub const fn customised(&self) -> &BTreeMap<PackageAttr, CustomChange> {
        &self.customised
    }

    /// Without any change left, the package is the one of nixpkgs again.
    pub fn stage_customised(
        &mut self,
        attr: &PackageAttr,
        custom: Customisation,
        managed: &ManagedState,
    ) -> Result<(), StageError> {
        drakeflake_validate::parse_package(attr.as_str()).map_err(StageError::Package)?;

        let added = self.adds_customised(attr) && !installs(managed, attr);

        match custom.scope {
            CustomScope::Package => {
                self.packages.remove(attr);
            }
            CustomScope::Overlay if added => {
                self.packages.insert(attr.clone(), PackageChange::Add);
            }
            CustomScope::Overlay => {}
        }

        let change = if custom.is_empty() {
            CustomChange::Remove
        } else {
            customised("pkgs", &custom, PatchText::Empty, "").map_err(StageError::Customised)?;
            CustomChange::Set(Box::new(custom))
        };

        self.customised.insert(attr.clone(), change);
        self.normalize(managed);
        Ok(())
    }

    pub(super) fn adds_customised(&self, attr: &PackageAttr) -> bool {
        matches!(
            self.customised.get(attr),
            Some(CustomChange::Set(custom)) if custom.scope == CustomScope::Package
        )
    }

    /// A change of the package itself takes the place of one that installs it customised.
    pub(super) fn drop_customised(&mut self, attr: &PackageAttr) {
        if self.adds_customised(attr) {
            self.customised.remove(attr);
        }
    }

    pub(super) fn plan_customised(&self, plan: &mut ManagedState) {
        for (attr, staged) in &self.customised {
            // The package stays installed when only its build goes back or moves into an overlay.
            if installs(plan, attr) {
                plan.packages.insert(attr.clone());
            }

            match staged {
                CustomChange::Set(custom) => {
                    if custom.scope == CustomScope::Package {
                        plan.packages.remove(attr);
                        plan.pinned.remove(attr);
                    }

                    plan.customised
                        .insert(attr.clone(), Customisation::clone(custom));
                }
                CustomChange::Remove => {
                    plan.customised.remove(attr);
                }
            }
        }
    }

    pub(super) fn normalize_customised(&mut self, managed: &ManagedState) {
        self.customised.retain(|attr, staged| match staged {
            CustomChange::Set(custom) => managed.customised.get(attr) != Some(&**custom),
            CustomChange::Remove => managed.customised.contains_key(attr),
        });
    }
}

/// The customised package is in the list of the system. With an overlay only its build changes.
pub fn installs(state: &ManagedState, attr: &PackageAttr) -> bool {
    state
        .customised
        .get(attr)
        .is_some_and(|custom| custom.scope == CustomScope::Package)
}

pub fn uninstall(state: &mut ManagedState, attr: &PackageAttr) {
    if installs(state, attr) {
        state.customised.remove(attr);
    }
}
