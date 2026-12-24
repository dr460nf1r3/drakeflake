//! Apps with names, icons and descriptions, as far as the loaded system has a package for them.

use core::str::FromStr as _;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;

use drakeflake_catalog::{App, Catalog, CatalogError, Languages, Store};
use drakeflake_evaluate::cache::PACKAGES_FILE;
use drakeflake_evaluate::known_packages_current;
use drakeflake_flake::{Nix, Target};
use drakeflake_render::PackageAttr;
use drakeflake_store::PackageIndex;

use super::Hub;

const FOLDER: &str = "app-catalog";

#[derive(Debug)]
pub enum CatalogMsg {
    Loaded(Result<Loaded, CatalogError>),
    Downloaded(Result<(), CatalogError>),
    NewerFound,
}

#[derive(Debug)]
pub enum Loaded {
    /// Nothing was downloaded yet.
    Absent,
    /// The packages of the system are not indexed yet.
    NoPackages,
    Shown {
        catalog: Catalog,
        icons: PathBuf,
    },
}

pub fn load(hub: &Arc<Hub>, languages: Languages) {
    hub.spawn_background("apps-load", move |hub, nix| {
        let loaded =
            read(hub, nix, &languages).inspect_err(|error| log::warn!("no list of apps: {error}"));

        hub.mail.catalog.post(CatalogMsg::Loaded(loaded));
    });
}

pub fn download(hub: &Arc<Hub>, languages: Languages) {
    hub.spawn_persistent("apps-download", move |hub, nix| {
        let _activity = hub
            .console()
            .activity("apps", "Downloading the list of apps…");

        let result = store(hub)
            .and_then(|store| store.download(nix.context(), &languages))
            .inspect_err(|error| log::error!("cannot download the list of apps: {error}"));

        hub.mail.catalog.post(CatalogMsg::Downloaded(result));
    });
}

/// Asks for the version alone. Without an answer the stored list just stays.
pub fn look_for_newer(hub: &Arc<Hub>) {
    hub.spawn_persistent("apps-newer", |hub, nix| {
        match store(hub).and_then(|store| store.has_newer(nix.context())) {
            Ok(true) => hub.mail.catalog.post(CatalogMsg::NewerFound),
            Ok(false) => log::debug!("the list of apps is the newest one"),
            Err(error) => log::debug!("no answer about a newer list of apps: {error}"),
        }
    });
}

fn store(hub: &Hub) -> Result<Store, CatalogError> {
    let root = hub.caches().path().ok_or(CatalogError::NoFolder)?;

    Ok(Store::at(root.join(FOLDER)))
}

fn read(hub: &Hub, nix: &Nix, languages: &Languages) -> Result<Loaded, CatalogError> {
    let store = store(hub)?;

    let Some(mut catalog) = store.load(languages)? else {
        return Ok(Loaded::Absent);
    };

    let Some(known) = hub
        .target()
        .and_then(|target| known_attrs(hub, nix, &target, &catalog.apps))
    else {
        return Ok(Loaded::NoPackages);
    };

    let total = catalog.apps.len();
    catalog.apps.retain(|app| known.contains(app.attr.as_str()));

    log::info!(
        "{} apps listed, {} left out without a package",
        catalog.apps.len(),
        total - catalog.apps.len()
    );

    Ok(Loaded::Shown {
        catalog,
        icons: store.icons(),
    })
}

/// The index lists no packages inside of sets, so Nix is asked for those.
fn known_attrs(
    hub: &Hub,
    nix: &Nix,
    target: &Target,
    apps: &[App],
) -> Option<HashSet<PackageAttr>> {
    let cache = hub.caches().for_target(target);
    let index = cache.read_parsed(PACKAGES_FILE, PackageIndex::from_str)?;

    let attrs: HashSet<PackageAttr> = apps
        .iter()
        .map(|app| PackageAttr::from(app.attr.as_str()))
        .collect();

    let (mut nested, mut known): (Vec<PackageAttr>, Vec<PackageAttr>) = attrs
        .into_iter()
        .partition(|attr| attr.as_str().contains('.'));

    nested.sort_unstable();
    known.retain(|attr| index.contains(attr));

    match known_packages_current(nix, target, &cache, &nested) {
        Ok(found) => known.extend(found),
        // Another system is being loaded, and its packages ask again.
        Err(error) if error.is_cancelled() => return None,
        Err(error) => hub.log_warn(format!("Apps of package sets are not listed: {error}")),
    }

    Some(known.into_iter().collect())
}

#[cfg(test)]
mod tests;
