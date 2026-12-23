use core::cmp::Reverse;
use core::time::Duration;
use std::ffi::OsStr;
use std::path::Path;
use std::time::SystemTime;

pub const PROFILES: &str = "/nix/var/nix/profiles";

/// Fewer are not worth a cleanup.
const MANY: usize = 10;

// The defaults of the Cleanup page.
const KEEP_NEWEST: usize = 5;
const KEEP_RECENT: Duration = Duration::from_hours(7 * 24);

/// How many system generations a cleanup would delete, 0 when they are few.
#[must_use = "this only counts the links"]
pub fn old_generations(profiles: &Path, now: SystemTime) -> usize {
    let entries = match std::fs::read_dir(profiles) {
        Ok(entries) => entries,
        Err(err) => {
            drakeflake_log::debug!("generations not counted: {}: {err}", profiles.display());
            return 0;
        }
    };

    let current = std::fs::read_link(profiles.join("system")).ok();
    let current = current.as_deref().and_then(Path::file_name);

    let mut generations: Vec<_> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| Some((generation(&entry.file_name())?, entry)))
        .collect();

    generations.sort_by_key(|(id, _)| Reverse(*id));

    let old = generations
        .into_iter()
        .skip(KEEP_NEWEST)
        .filter(|(_, entry)| Some(entry.file_name().as_os_str()) != current)
        .filter(|(_, entry)| {
            entry
                .metadata()
                .and_then(|link| link.modified())
                .is_ok_and(|made| now.duration_since(made).is_ok_and(|age| age > KEEP_RECENT))
        })
        .count();

    if old < MANY { 0 } else { old }
}

fn generation(link: &OsStr) -> Option<u32> {
    link.to_str()?
        .strip_prefix("system-")?
        .strip_suffix("-link")?
        .parse()
        .ok()
}

#[cfg(test)]
mod tests;
