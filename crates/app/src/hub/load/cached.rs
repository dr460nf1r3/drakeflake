use std::sync::Arc;

use drakeflake_evaluate::Cache;

use super::Loader;
use crate::hub::{OptionsMsg, PackagesMsg};

impl Loader<'_> {
    pub(super) fn load_cached(&self, cache: &Cache) -> bool {
        let installed = cache.installed();

        if !installed.is_empty() {
            self.post(|mail| {
                mail.packages
                    .post(PackagesMsg::Installed(installed.into_iter().collect()));
            });
        }

        if let Some(users) = cache.package_users() {
            self.post(|mail| mail.packages.post(PackagesMsg::Users(users)));
        }

        let tree = self.target.kind.into();
        let options = cache.options(&tree);
        let index_shown = options.is_some();

        if let Some(options) = options {
            self.post(|mail| mail.post_options(OptionsMsg::Index(Arc::new(options))));
        }

        if let Some(snapshot) = cache.values(&tree) {
            self.post(|mail| mail.post_options(OptionsMsg::Snapshot(Arc::new(snapshot))));
        }

        if let Some(index) = cache.packages() {
            self.post(|mail| mail.packages.post(PackagesMsg::Index(Arc::new(index))));
        }

        index_shown
    }
}
