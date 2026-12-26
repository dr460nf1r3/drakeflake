use std::collections::BTreeSet;

use drakeflake_file::{Allowance, EntryChange, OptionState, Owner, Place, SettingName};
use drakeflake_render::{OptionName, PackageAttr, SpecialisationName};
use drakeflake_state::ManagedOption;
use serde_json::{Value, json};

use super::ChangeModel;
use super::check::CheckState;
use super::json::{settings_in_specialisation, settings_value, specialisation};
use crate::hub::ownfiles::Typed;

impl ChangeModel {
    pub(super) fn stage(
        &mut self,
        option: OptionName,
        value: ManagedOption,
        settings: &Value,
    ) -> String {
        let name = settings
            .get("specialisation")
            .and_then(Value::as_str)
            .unwrap_or_default();

        self.scoped(name, |model, scope| {
            let setting = SettingName {
                specialisation: scope.cloned(),
                option,
            };

            let settings = match scope {
                Some(_) => settings_in_specialisation(&value, settings),
                None => settings.clone(),
            };

            let staged = model.changes.of_mut(scope).stage_option(
                &setting.option,
                value,
                &settings,
                model.managed.of(scope),
            );

            match staged {
                Ok(needed) => {
                    model.normalize();

                    if let Some(needed) = needed
                        && model
                            .checks
                            .get(&setting)
                            .is_none_or(|check| check.input != needed.key)
                    {
                        model.request_check(setting, needed);
                    }

                    model.refresh();
                    String::new()
                }
                Err(error) => {
                    log::debug!("not staging {setting}: {error}");
                    error.to_string()
                }
            }
        })
    }

    pub(super) fn scoped(
        &mut self,
        name: &str,
        change: impl FnOnce(&mut Self, Option<&SpecialisationName>) -> String,
    ) -> String {
        match specialisation(name) {
            Ok(scope) => change(self, scope.as_ref()),
            Err(error) => error.to_string(),
        }
    }

    pub(super) fn reset_in(&mut self, option: OptionName, scope: Option<&SpecialisationName>) {
        log::debug!("staging reset of {option} in {scope:?}");

        self.changes
            .of_mut(scope)
            .stage_reset(option, self.managed.of(scope));
        self.normalize();
        self.refresh();
    }

    pub(super) fn allow(&mut self, allowance: Allowance) {
        log::debug!("staging {allowance:?}");
        self.changes.stage_allowance(allowance, &self.managed);
        self.refresh();
    }

    pub(super) fn allow_unfree(&mut self, name: String, mergeable: bool) {
        self.allow(if name == drakeflake_state::EVERY_UNFREE {
            Allowance::EveryUnfree
        } else {
            Allowance::Unfree {
                pname: name,
                mergeable,
            }
        });
    }

    pub(super) fn package_in(&mut self, attr: &str, add: bool, place: &str) -> String {
        let change = if add {
            EntryChange::Add
        } else {
            EntryChange::Remove
        };

        log::debug!("staging {change:?} of package {attr} in {place:?}");

        let place = match place.parse::<Place>() {
            Ok(place) => place,
            Err(error) => return error.to_string(),
        };

        match self
            .changes
            .stage_package_at(&place, attr, change, &self.managed)
        {
            Ok(()) => {
                if add {
                    let attr = attr.strip_prefix("pkgs.").unwrap_or(attr);
                    self.hub.check_packages(vec![attr.into()]);
                }

                self.normalize();
                self.refresh();
                String::new()
            }
            Err(error) => {
                log::debug!("not staging package {attr:?}: {error}");
                error.to_string()
            }
        }
    }

    pub(super) fn known_specialisations(&self) -> BTreeSet<&SpecialisationName> {
        let staged = self
            .changes
            .specialisations()
            .iter()
            .filter(|(_, changes)| !changes.is_empty())
            .map(|(name, _)| name);

        self.managed.specialisations.keys().chain(staged).collect()
    }

    pub(super) fn setting_value(&self, option: OptionName, name: &str) -> Value {
        let named = specialisation(name).unwrap_or_else(|error| {
            log::warn!("{error}");
            None
        });

        let scope = named.as_ref();
        let (changes, managed) = (self.changes.of(scope), self.managed.of(scope));
        let state = changes.option_state(&option, managed);
        let current = match state {
            OptionState::Set | OptionState::Managed => changes.current_option(&option, managed),
            OptionState::Reset | OptionState::Untouched => None,
        };

        let elsewhere: Vec<&SpecialisationName> = self
            .known_specialisations()
            .into_iter()
            .filter(|other| Some(*other) != scope && self.is_set(&option, other))
            .collect();

        let input = current.map_or("", |current| current.input.as_str());
        let settings = current.map_or_else(|| json!({}), settings_value);
        let setting = SettingName {
            specialisation: scope.cloned(),
            option: option.clone(),
        };

        let check = self.check_of(&setting);

        json!({
            "state": state.as_str(),
            "input": input,
            "settings": settings,
            "check": check.map(ToString::to_string).unwrap_or_default(),
            "checkMessage": check.map(CheckState::message).unwrap_or_default(),
            "elsewhere": elsewhere,
        })
    }

    pub(super) fn refusal_of(&self, typed: Value) -> String {
        match serde_json::from_value::<Typed>(typed) {
            Ok(typed) => typed
                .refusal(self.changes.option_state(&typed.name, &self.managed))
                .map(|refusal| refusal.to_string())
                .unwrap_or_default(),
            Err(error) => {
                log::warn!("cannot read a typed value: {error}");
                error.to_string()
            }
        }
    }

    fn is_set(&self, option: &OptionName, name: &SpecialisationName) -> bool {
        self.changes
            .of(Some(name))
            .current_option(option, self.managed.of(Some(name)))
            .is_some()
    }

    pub(super) fn package_scopes(&self, attr: &PackageAttr) -> Value {
        let specialisations = self.known_specialisations().into_iter().map(|name| {
            let place = Place {
                specialisation: Some(name.clone()),
                owner: Owner::System,
            };

            (name.to_string(), place)
        });

        let users = self
            .changes
            .user_places(&self.managed)
            .into_iter()
            .map(|owner| {
                let place = Place {
                    specialisation: None,
                    owner,
                };

                (place.owner.to_string(), place)
            });

        specialisations
            .chain(users)
            .map(|(name, place)| {
                let state = self.changes.package_state_at(&place, attr, &self.managed);
                json!({ "name": name, "state": state.as_str() })
            })
            .collect()
    }
}
