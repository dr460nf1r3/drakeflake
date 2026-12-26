use std::collections::HashSet;
use std::sync::Arc;

use drakeflake_flake::{PackageUser, SystemKind};
use drakeflake_recipes::{Config, Kind, World};
use drakeflake_render::{PackageAttr, UserName};
use drakeflake_state::ManagedState;
use drakeflake_store::{OptionIndex, PackageIndex, ValueSnapshot};

use crate::hub::Hub;
use crate::hub::recipes::Seen;

/// What a load told about the target.
#[derive(Default)]
pub struct Loaded {
    pub options: Option<Arc<OptionIndex>>,
    pub home: Option<Arc<OptionIndex>>,
    pub snapshot: Option<Arc<ValueSnapshot>>,
    pub home_snapshot: Option<Arc<ValueSnapshot>>,
    pub packages: Arc<PackageIndex>,
    pub installed: HashSet<PackageAttr>,
    pub users: Vec<PackageUser>,
    pub names: Vec<UserName>,
    pub saved: ManagedState,
    pub flake: Option<String>,
}

impl Loaded {
    /// `None` until the options are known.
    pub fn world<'a>(
        &'a self,
        hub: &Hub,
        home_user: Option<&'a UserName>,
        seen: Option<&'a Seen>,
    ) -> Option<World<'a>> {
        let kind = match hub.capabilities().kind {
            SystemKind::NixOs => Kind::Nixos,
            SystemKind::Home => Kind::Home,
            SystemKind::Darwin => Kind::Darwin,
        };

        Some(World {
            kind,
            options: self.options.as_deref()?,
            home: home_user.zip(self.home.as_deref()),
            packages: &self.packages,
            users: &self.names,
            facts: seen.and_then(|seen| seen.facts.as_deref()),
            values: seen.map(|seen| &seen.values),
            secrets: seen.map_or(&[], |seen| &seen.secrets),
            flake: self.flake.as_deref(),
        })
    }

    pub fn config<'a>(
        &'a self,
        seen: &'a Seen,
        plan: &'a ManagedState,
        home_user: Option<&UserName>,
    ) -> Config<'a> {
        Config {
            values: &seen.values,
            files: &seen.files,
            installed: &self.installed,
            installed_home: self
                .users
                .iter()
                .find(|user| Some(&user.name) == home_user)
                .map_or(&[], |user| &user.packages),
            saved: &self.saved,
            plan,
        }
    }

    pub fn snapshots(&self) -> Vec<Arc<ValueSnapshot>> {
        [&self.snapshot, &self.home_snapshot]
            .into_iter()
            .flatten()
            .cloned()
            .collect()
    }
}
