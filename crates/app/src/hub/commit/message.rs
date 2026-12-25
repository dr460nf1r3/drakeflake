#[cfg(test)]
mod tests;

use std::collections::BTreeSet;

use drakeflake_file::ModuleKind;
use drakeflake_flake::lock::LockedInput;
use drakeflake_render::{OptionName, SpecialisationName};
use drakeflake_state::ManagedState;

use crate::hub::customise::{customised, recustomised};
use crate::hub::pins;

pub const COMMIT_SUBJECT: &str = "drakeflake: update config";

const MAX_BULLETS: usize = 20;

#[must_use = "the message is only built, nothing is committed"]
pub fn commit_body(
    previous: Option<&ManagedState>,
    plan: &ManagedState,
    old_lock: Option<&[LockedInput]>,
    new_lock: Option<&[LockedInput]>,
    kind: ModuleKind,
) -> String {
    let mut bullets =
        previous.map_or_else(Vec::new, |before| cap(state_bullets(before, plan, kind)));

    bullets.extend(lock_bullets(old_lock, new_lock));
    bullets.join("\n")
}

fn state_bullets(before: &ManagedState, plan: &ManagedState, kind: ModuleKind) -> Vec<String> {
    let names: BTreeSet<&SpecialisationName> = before
        .specialisations
        .keys()
        .chain(plan.specialisations.keys())
        .collect();

    let inner = names.into_iter().flat_map(|name| {
        option_bullets(before.of(Some(name)), plan.of(Some(name)), kind)
            .into_iter()
            .map(move |change| format!("- specialisation {name}: {change}"))
    });

    option_bullets(before, plan, kind)
        .into_iter()
        .map(|change| format!("- {change}"))
        .chain(inner)
        .collect()
}

fn option_bullets(before: &ManagedState, plan: &ManagedState, kind: ModuleKind) -> Vec<String> {
    let mut names: Vec<&OptionName> = before.options.keys().chain(plan.options.keys()).collect();
    names.sort();
    names.dedup();

    let mut bullets: Vec<String> = names
        .into_iter()
        .filter_map(|name| {
            match (
                before.options.contains_key(name),
                plan.options.contains_key(name),
            ) {
                (true, false) => Some(format!("{name} removed")),
                (false, true) => Some(format!("{name} added")),
                (true, true) if before.options.get(name) != plan.options.get(name) => {
                    Some(format!("{name} changed"))
                }
                _ => None,
            }
        })
        .collect();

    if before.packages != plan.packages {
        let change = if plan.packages.is_empty() {
            "removed"
        } else if before.packages.is_empty() {
            "added"
        } else {
            "changed"
        };

        bullets.push(format!("{} {change}", kind.packages_path()));
    }

    let old = &pins::taken(before) | &customised(before);
    let new = &pins::taken(plan) | &customised(plan);
    bullets.extend(old.difference(&new).map(|name| format!("{name} removed")));
    bullets.extend(new.difference(&old).map(|name| format!("{name} added")));
    bullets.extend(
        pins::moved(before, plan).map(|(label, from, to)| format!("{label}: {from} -> {to}")),
    );
    bullets.extend(
        recustomised(before, plan)
            .into_iter()
            .map(|name| format!("{name} changed")),
    );
    bullets.sort();

    bullets
}

fn locked(input: &LockedInput) -> (Option<&str>, Option<&str>) {
    (input.rev.as_deref(), input.locked_url.as_deref())
}

fn lock_bullets(old_lock: Option<&[LockedInput]>, new_lock: Option<&[LockedInput]>) -> Vec<String> {
    let (Some(before), Some(new_lock)) = (old_lock, new_lock) else {
        return Vec::new();
    };

    let mut bullets = Vec::new();

    for input in new_lock {
        match before.iter().find(|old| old.name == input.name) {
            None => bullets.push(format!("- {} added", input.name)),
            Some(old) if locked(old) != locked(input) => bullets.push(format!(
                "- {}: {} -> {}",
                input.name,
                describe_locked(old),
                describe_locked(input)
            )),
            Some(_) => {}
        }
    }

    for old in before {
        if !new_lock.iter().any(|input| input.name == old.name) {
            bullets.push(format!("- {} removed", old.name));
        }
    }

    bullets.sort();
    cap(bullets)
}

fn describe_locked(input: &LockedInput) -> String {
    if let Some(rev) = input.rev.as_deref() {
        return rev.chars().take(7).collect();
    }

    if let Some(url) = input.locked_url.as_deref() {
        return url.to_owned();
    }

    input.source.clone()
}

fn cap(mut bullets: Vec<String>) -> Vec<String> {
    if bullets.len() > MAX_BULLETS {
        let more = bullets.len() - MAX_BULLETS;
        bullets.truncate(MAX_BULLETS);
        bullets.push(format!("- … and {more} more changes"));
    }

    bullets
}
