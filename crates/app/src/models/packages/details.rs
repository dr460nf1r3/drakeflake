use drakeflake_render::PackageAttr;
use serde::Serialize;
use serde_json::Value;

use super::PackageModel;
use crate::models::value_state::ValueState;

#[derive(Serialize)]
struct PackageDetails<'a> {
    attr: &'a PackageAttr,
    known: bool,
    summary: Option<PackageSummary<'a>>,
    installed: bool,
    #[serde(rename = "installedIn")]
    installed_in: Vec<String>,
    state: ValueState,
    meta: Option<&'a Value>,
    error: String,
}

#[derive(Serialize)]
struct PackageSummary<'a> {
    version: &'a str,
    description: &'a str,
}

impl PackageModel {
    pub(super) fn details_value(&self, attr: &PackageAttr) -> Value {
        let active = self.active();
        let summary = active
            .entry_by_attr(attr)
            .or_else(|| self.index.entry_by_attr(attr))
            .map(|info| PackageSummary {
                version: &info.version,
                description: &info.description,
            });

        let (state, meta, error) = match self.details.get(attr) {
            Some(Ok(meta)) => (ValueState::Ready, Some(meta), String::new()),
            Some(Err(error)) => (ValueState::Error, None, error.to_string()),
            None if self.pending.contains(attr) => (ValueState::Loading, None, String::new()),
            None => (ValueState::Unknown, None, String::new()),
        };

        serde_json::json!(PackageDetails {
            attr,
            known: summary.is_some(),
            summary,
            installed: self.is_installed(attr),
            installed_in: self.installed_in(attr),
            state,
            meta,
            error,
        })
    }
}
