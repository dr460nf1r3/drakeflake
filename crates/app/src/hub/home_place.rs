//! Whether a Home Manager configuration is written for the user and machine that opened it.

use drakeflake_evaluate::Cache;
use drakeflake_flake::{HomeOwner, Nix, SystemKind, Target, home_owner};
use serde::{Deserialize, Serialize};

use super::CacheUse;
use super::services::Services;

const OWNER_FILE: &str = "home-owner.json";

#[derive(Serialize, Deserialize)]
struct CachedOwner {
    /// The host list and the owner both follow from the sources of the flake.
    key: String,
    owner: HomeOwner,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum HomePlace {
    #[default]
    Here,
    /// Its files belong to another user, or its programs do not run here.
    Elsewhere,
}

/// Read before the target is shown, so a home of someone else never offers to switch.
pub(super) fn find(
    services: Services<'_>,
    nix: &Nix,
    target: &Target,
    cache_use: CacheUse,
) -> HomePlace {
    if target.kind != SystemKind::Home {
        return HomePlace::Here;
    }

    let generated = services.session.generated_paths_of(&target.flake);
    let key = drakeflake_flake::hosts_key(nix.context(), &target.flake, &generated);
    let cache = services.caches.for_target(target);
    let known = match cache_use {
        CacheUse::Reuse => cache
            .read_parsed(OWNER_FILE, |text| serde_json::from_str::<CachedOwner>(text))
            .filter(|cached| Some(&cached.key) == key.as_ref())
            .map(|cached| cached.owner),
        CacheUse::Rebuild => None,
    };

    let _activity = services
        .console
        .activity("home-owner", "Checking whose home this is…");

    known
        .or_else(|| {
            let owner = ask(nix, target)?;

            Some(match key {
                Some(key) => keep(&cache, CachedOwner { key, owner }),
                None => owner,
            })
        })
        .map_or_else(HomePlace::default, |owner| place(&owner))
}

/// The activation script asks for the user and the folder itself, so an unread owner may go on.
fn ask(nix: &Nix, target: &Target) -> Option<HomeOwner> {
    home_owner(nix, target)
        .inspect_err(|error| log::warn!("cannot tell whose home {} is: {error}", target.host))
        .ok()
}

fn keep(cache: &Cache, cached: CachedOwner) -> HomeOwner {
    let written = serde_json::to_string(&cached)
        .map_err(std::io::Error::from)
        .and_then(|text| cache.write(OWNER_FILE, &text));

    if let Err(error) = written {
        log::warn!("the owner of the home is not kept: {error}");
    }

    cached.owner
}

fn place(owner: &HomeOwner) -> HomePlace {
    let user = std::env::var("USER").ok();

    if owner.is(user.as_deref(), drakeflake_fs::home_dir().as_deref()) {
        HomePlace::Here
    } else {
        log::info!("the home belongs to {} on {}", owner.user, owner.platform);
        HomePlace::Elsewhere
    }
}

pub(super) fn is_mine(nix: &Nix, target: &Target) -> bool {
    ask(nix, target).is_some_and(|owner| place(&owner) == HomePlace::Here)
}

#[cfg(test)]
mod tests;
