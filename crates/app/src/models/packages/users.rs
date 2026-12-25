use drakeflake_flake::PackageUser;
use drakeflake_render::PackageAttr;
use serde_json::{Value, json};

use super::PackageModel;
use super::search::Refresh;
use crate::hub::package_policy::Problem;

impl PackageModel {
    pub(super) fn on_users(&mut self, users: Vec<PackageUser>) -> Refresh {
        self.users = users;
        self.refresh_installed();
        Refresh::when(self.only_installed)
    }

    pub(super) fn on_problems(&mut self, checked: &[PackageAttr], found: Vec<Problem>) -> Refresh {
        self.problems
            .retain(|problem| !checked.contains(&problem.attr));

        self.problems.extend(found);
        Refresh::Nothing
    }

    pub(super) fn users_value(&self) -> Value {
        self.users
            .iter()
            .map(|user| json!({ "name": user.name, "place": place(user) }))
            .collect()
    }

    pub(super) fn is_installed(&self, attr: &PackageAttr) -> bool {
        self.installed.contains(attr) || self.owners(attr).next().is_some()
    }

    /// Empty text is the system.
    pub(super) fn installed_in(&self, attr: &PackageAttr) -> Vec<String> {
        self.installed
            .contains(attr)
            .then(String::new)
            .into_iter()
            .chain(self.owners(attr).map(place))
            .collect()
    }

    fn owners(&self, attr: &PackageAttr) -> impl Iterator<Item = &PackageUser> {
        self.users
            .iter()
            .filter(move |user| user.packages.iter().any(|name| name == attr))
    }

    pub(super) fn open_problems(&self, attr: &str) -> Value {
        let plan = self.hub.staged_plan();

        let open: Vec<&Problem> = self
            .problems
            .iter()
            .filter(|problem| attr.is_empty() || problem.attr == attr)
            .filter(|problem| !problem.is_solved(&plan))
            .filter(|problem| plan.every_package().any(|staged| *staged == problem.attr))
            .collect();

        json!(open)
    }
}

fn place(user: &PackageUser) -> String {
    let kind = if user.home { "home" } else { "user" };
    format!("{kind}:{}", user.name)
}

#[cfg(test)]
mod tests;
