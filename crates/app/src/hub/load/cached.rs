use core::str::FromStr as _;
use std::sync::Arc;

use drakeflake_evaluate::Cache;
use drakeflake_evaluate::cache::{INSTALLED_FILE, OPTIONS_FILE, PACKAGES_FILE, VALUES_FILE};
use drakeflake_render::PackageAttr;
use drakeflake_store::{OptionIndex, PackageIndex, ValueSnapshot};

use super::Loader;
use crate::hub::{OptionsMsg, PackagesMsg};

impl Loader<'_> {
    pub(super) fn load_cached(&self, cache: &Cache) -> bool {
        let installed = cache.read_list(INSTALLED_FILE);

        if !installed.is_empty() {
            self.post(|mail| {
                mail.packages.post(PackagesMsg::Installed(
                    installed.into_iter().map(PackageAttr::from).collect(),
                ));
            });
        }

        let options = cache.read_parsed(OPTIONS_FILE, OptionIndex::from_str);
        let index_shown = options.is_some();

        if let Some(options) = options {
            self.post(|mail| mail.post_options(OptionsMsg::Index(Arc::new(options))));
        }

        if let Some(snapshot) = cache.read_parsed(VALUES_FILE, ValueSnapshot::from_str) {
            self.post(|mail| mail.post_options(OptionsMsg::Snapshot(Arc::new(snapshot))));
        }

        if let Some(index) = cache.read_parsed(PACKAGES_FILE, PackageIndex::from_str) {
            self.post(|mail| mail.packages.post(PackagesMsg::Index(Arc::new(index))));
        }

        index_shown
    }
}
