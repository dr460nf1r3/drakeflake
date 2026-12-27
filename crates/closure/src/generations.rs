use core::cmp::Reverse;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::links::Link;

pub const SYSTEM_PROFILE: &str = "/nix/var/nix/profiles/system";
const PER_USER: &str = "/nix/var/nix/profiles/per-user";
const HOME_PROFILES: &str = ".local/state/nix/profiles";
pub const DAY: u64 = 24 * 60 * 60;

/// What stays of every profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Retention {
    pub keep: u32,
    pub days: u32,
}

impl Retention {
    pub(crate) fn is_recent(self, modified: u64, now: u64) -> bool {
        modified >= now.saturating_sub(u64::from(self.days).saturating_mul(DAY))
    }

    /// The generations of `profile` that a cleanup deletes, the newest first. One without a date stays.
    #[must_use = "only picks the generations"]
    pub fn doomed<'a>(self, profile: &Path, links: &'a [Link], now: u64) -> Vec<&'a Link> {
        let selected = selected_in(profile);

        let mut newest_first: Vec<&Link> = links.iter().collect();
        newest_first.sort_by_key(|link| Reverse(number(link)));

        newest_first
            .into_iter()
            .skip(usize::try_from(self.keep.max(1)).unwrap_or(usize::MAX))
            .filter(|link| number(link) != selected)
            .filter(|link| {
                link.modified
                    .is_some_and(|modified| !self.is_recent(modified, now))
            })
            .collect()
    }

    /// Keeps enough of the newest generations that none of `spared` goes, for nh, which cannot
    /// leave out a single one.
    #[must_use = "returns the changed numbers"]
    pub fn sparing(self, profile: &Path, links: &[Link], spared: &[String], now: u64) -> Self {
        let doomed = self.doomed(profile, links, now);

        // Two generations can be the same system, and one of them is enough.
        let stays = |target: &String| {
            links
                .iter()
                .any(|link| link.target == *target && !doomed.contains(&link))
        };

        let oldest = doomed
            .iter()
            .copied()
            .filter(|link| spared.contains(&link.target) && !stays(&link.target))
            .filter_map(number)
            .min();

        let Some(oldest) = oldest else {
            return self;
        };

        let reaching = links
            .iter()
            .filter(|link| number(link) >= Some(oldest))
            .count();

        Self {
            keep: u32::try_from(reaching).unwrap_or(u32::MAX),
            ..self
        }
    }
}

#[must_use = "only reads the name"]
pub fn number(link: &Link) -> Option<u32> {
    generation_number(&link.path).map(|(_, number)| number)
}

/// The generation that `profile` points at, for a system the default at boot.
#[must_use = "only reads the link"]
pub fn selected_in(profile: &Path) -> Option<u32> {
    generation_number(&profile.read_link().ok()?).map(|(_, number)| number)
}

/// `system` and 12 of `/nix/var/nix/profiles/system-12-link`.
pub fn generation_number(link: &Path) -> Option<(&str, u32)> {
    let name = link.file_name()?.to_str()?;
    let (profile, number) = name.strip_suffix("-link")?.rsplit_once('-')?;
    Some((profile, number.parse().ok()?))
}

/// Only in these folders does a cleanup look for profiles.
pub fn in_profiles(link: &Path) -> bool {
    link.parent().is_some_and(|dir| {
        Some(dir) == Path::new(SYSTEM_PROFILE).parent()
            || dir.parent() == Some(Path::new(PER_USER))
            || dir.ends_with(HOME_PROFILES)
    })
}

/// The newest first.
#[must_use = "only lists the profile"]
pub fn generations_of(profile: &Path) -> Vec<Link> {
    let name = profile.file_name().and_then(|name| name.to_str());

    let mut found: Vec<Link> = links_beside(profile)
        .filter(|link| {
            generation_number(link).is_some_and(|(of_profile, _)| Some(of_profile) == name)
        })
        .filter_map(|link| {
            let target = link.read_link().ok()?.into_os_string().into_string().ok()?;
            Some(Link::new(link, target))
        })
        .collect();

    found.sort_by_key(|link| Reverse(number(link)));
    found
}

/// The profiles this user can clean without root rights.
#[must_use = "only lists the profiles"]
pub fn own_profiles(home: &Path, user: Option<&str>) -> Vec<PathBuf> {
    let mut profiles: Vec<PathBuf> = core::iter::once(home.join(HOME_PROFILES))
        .chain(user.map(|user| Path::new(PER_USER).join(user)))
        .flat_map(|dir| links_beside(&dir.join("profile")).collect::<Vec<_>>())
        .filter(|link| {
            link.read_link()
                .is_ok_and(|target| generation_number(&target).is_some())
        })
        .collect();

    profiles.sort();
    profiles
}

/// The profile Home Manager keeps when it runs on its own.
#[must_use = "only looks for the profile"]
pub fn home_profile(home: &Path, user: Option<&str>) -> Option<PathBuf> {
    core::iter::once(home.join(HOME_PROFILES))
        .chain(user.map(|user| Path::new(PER_USER).join(user)))
        .map(|dir| dir.join("home-manager"))
        .find(|profile| profile.is_symlink())
}

fn links_beside(profile: &Path) -> impl Iterator<Item = PathBuf> {
    profile
        .parent()
        .and_then(|dir| {
            dir.read_dir()
                .inspect_err(|err| {
                    if err.kind() != ErrorKind::NotFound {
                        log::warn!("cannot list the generations in {}: {err}", dir.display());
                    }
                })
                .ok()
        })
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_symlink())
}

#[cfg(test)]
mod tests;
