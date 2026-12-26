use std::collections::BTreeSet;
use std::sync::Arc;

use drakeflake_evaluate::unit_definitions_for;
use drakeflake_flake::{FlakeError, OptionSource, UnitDefinition};
use drakeflake_render::{OptionName, UserName, render_attr_name};
use drakeflake_units::{Manager, UnitName};

use super::{UnitKey, UnitsMsg};
use crate::hub::{Hub, Ticket};

const MOUNT: &str = "mount";
const MODULAR: &str = "modular";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Definition {
    /// The option tree that holds it.
    pub tree: OptionSource,
    pub found: UnitDefinition,
}

/// The units that the options of the loaded configuration define.
#[derive(Debug, Clone, Default)]
pub struct Definitions {
    all: Vec<Definition>,
    units: BTreeSet<UnitKey>,
}

impl Definition {
    const fn manager(&self) -> Manager {
        if self.found.user {
            Manager::User
        } else {
            Manager::System
        }
    }

    /// `None` for a modular service, which names its units itself.
    fn unit(&self) -> Option<UnitKey> {
        let (kind, name) = (&self.found.kind, &self.found.name);

        let name = match kind.as_str() {
            MODULAR => return None,
            MOUNT => UnitName::of_mount(name),
            _ => format!("{name}.{kind}").parse().ok()?,
        };

        Some(UnitKey {
            manager: self.manager(),
            name,
        })
    }

    /// nixpkgs names the units of `system.services.web` `web` and `web-<part>`.
    fn is_modular_of(&self, unit: &UnitKey) -> bool {
        let stem = unit.name.parts().0;

        self.found.kind == MODULAR
            && self.manager() == unit.manager
            && stem
                .strip_prefix(self.found.name.as_str())
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('-'))
    }

    /// The option that holds the unit as one of its entries.
    #[must_use = "only names the option"]
    pub fn parent(&self) -> String {
        let kind = &self.found.kind;

        let parent = match kind.as_str() {
            MODULAR => "system.services".to_owned(),
            MOUNT => "fileSystems".to_owned(),
            _ if self.found.user => format!("systemd.user.{kind}s"),
            _ => format!("systemd.{kind}s"),
        };

        self.tree.prefix() + &parent
    }

    #[must_use = "only names the option"]
    pub fn option(&self) -> OptionName {
        let name = render_attr_name(&self.found.name);
        OptionName::from(format!("{}.{name}", self.parent()))
    }
}

impl From<Vec<Definition>> for Definitions {
    fn from(all: Vec<Definition>) -> Self {
        Self {
            units: all.iter().filter_map(Definition::unit).collect(),
            all,
        }
    }
}

impl Definitions {
    pub const fn units(&self) -> &BTreeSet<UnitKey> {
        &self.units
    }

    pub fn contains(&self, unit: &UnitKey) -> bool {
        self.units.contains(unit)
            || template(unit).is_some_and(|template| self.units.contains(&template))
            || self.all.iter().any(|one| one.is_modular_of(unit))
    }

    /// An instance has its own definition or that of its template.
    pub fn behind(&self, unit: &UnitKey) -> Vec<&Definition> {
        let of = |wanted: &UnitKey| {
            self.all
                .iter()
                .filter(|one| one.unit().as_ref() == Some(wanted))
                .collect::<Vec<_>>()
        };

        let modular = || {
            self.all
                .iter()
                .filter(|one| one.is_modular_of(unit))
                .collect()
        };

        Some(of(unit))
            .filter(|found| !found.is_empty())
            .or_else(|| {
                template(unit)
                    .map(|template| of(&template))
                    .filter(|found| !found.is_empty())
            })
            .unwrap_or_else(modular)
    }
}

fn template(unit: &UnitKey) -> Option<UnitKey> {
    Some(UnitKey {
        manager: unit.manager,
        name: unit.name.template()?,
    })
}

pub fn define(hub: &Arc<Hub>) -> Ticket {
    hub.ask_about_target(
        "unit definitions",
        |job, target| {
            let cache = job.hub.caches().for_target(target);
            let fingerprint = drakeflake_flake::fingerprint(&job.nix, target)?;
            let read = |tree: OptionSource| {
                let found = unit_definitions_for(&job.nix, target, &cache, &tree, &fingerprint)?;

                Ok::<_, FlakeError>(found.into_iter().map(move |found| Definition {
                    tree: tree.clone(),
                    found,
                }))
            };

            let mut all: Vec<Definition> = read(target.kind.into())?.collect();

            let own_home = std::env::var("USER")
                .ok()
                .map(UserName::from)
                .filter(|user| cache.home_users().unwrap_or_default().contains(user));

            if let Some(user) = own_home {
                match read(OptionSource::HomeManager(user)) {
                    Ok(found) => all.extend(found),
                    Err(error) => log::warn!("the units of the home are unknown: {error}"),
                }
            }

            Ok(Definitions::from(all))
        },
        |mail, reply| mail.units.post(UnitsMsg::Defined(reply)),
    )
}

#[cfg(test)]
mod tests;
