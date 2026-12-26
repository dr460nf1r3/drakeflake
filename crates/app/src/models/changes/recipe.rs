use drakeflake_file::Owner;
use drakeflake_recipes::{Bundle, PackageMove};

use super::ChangeModel;
use super::json::settings_value;
use crate::hub::recipes::RecipesMsg;

impl ChangeModel {
    /// One refused part takes back the others, since half a recipe can be worse than none.
    pub(super) fn stage_recipe(&mut self, bundle: Bundle) {
        let before = self.changes.clone();
        let result = self.stage_bundle(bundle);

        if let Err(error) = &result {
            log::warn!("a recipe was not staged: {error}");
            self.changes = before;
        }

        self.hub.mail().recipes.post(RecipesMsg::Staged(result));
    }

    fn stage_bundle(&mut self, bundle: Bundle) -> Result<(), String> {
        for (name, value) in bundle.options {
            let Some(option) = value else {
                self.reset_in(name, None);
                continue;
            };

            let settings = settings_value(&option);
            let refused = self.stage(name.clone(), option, &settings);

            if !refused.is_empty() {
                return Err(format!("{name}: {refused}"));
            }
        }

        for PackageMove { attr, home, add } in bundle.packages {
            let owner = home.map_or(Owner::System, Owner::Home);
            let refused = self.package_in(attr.as_str(), add, &owner.to_string());

            if !refused.is_empty() {
                return Err(format!("{attr}: {refused}"));
            }
        }

        Ok(())
    }
}
