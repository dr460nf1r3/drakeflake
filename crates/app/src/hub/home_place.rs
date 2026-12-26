//! Whether a Home Manager configuration is written for the user and machine that opened it.

use drakeflake_evaluate::owner_of_home;
use drakeflake_flake::{FlakeError, HomeOwner, Nix, SystemKind, Target, home_owner};

use super::CacheUse;
use super::services::Services;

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

    let _activity = services
        .console
        .activity("home-owner", "Checking whose home this is…");

    known(
        target,
        owner_of_home(&cache, key.as_deref(), cache_use, || {
            home_owner(nix, target)
        }),
    )
    .map_or_else(HomePlace::default, |owner| place(&owner))
}

/// The activation script asks for the user and the folder itself, so an unread owner may go on.
fn known(target: &Target, owner: Result<HomeOwner, FlakeError>) -> Option<HomeOwner> {
    owner
        .inspect_err(|error| {
            log::log!(
                error.log_level(),
                "cannot tell whose home {} is: {error}",
                target.host
            );
        })
        .ok()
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
    known(target, home_owner(nix, target)).is_some_and(|owner| place(&owner) == HomePlace::Here)
}

#[cfg(test)]
mod tests;
