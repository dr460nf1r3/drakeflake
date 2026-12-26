use core::cmp::Reverse;
use std::collections::BTreeMap;

use drakeflake_closure::{Build, Builds, ByHand, Closure, Origin, Package};
use drakeflake_flake::BuildCause;
use serde_json::{Value, json};

const SHOWN: usize = 300;
const CHAINS: usize = 8;

pub fn search(closure: &Closure, query: &str, order: &str, several: bool) -> Value {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();

    let mut found: Vec<&Package> = closure
        .packages()
        .filter(|package| !several || package.several)
        .filter(|package| {
            let path = package.path.to_lowercase();
            words.iter().all(|word| path.contains(word))
        })
        .collect();

    match order {
        "size" => found.sort_by_key(|package| Reverse(package.size)),
        "name" => found.sort_by_key(|package| package.name.name.to_lowercase()),
        _ => found.sort_by_key(|package| Reverse(package.freed)),
    }

    json!({
        "matches": found.len(),
        "rows": found.iter().take(SHOWN).map(|package| row(package)).collect::<Vec<_>>(),
    })
}

fn row(package: &Package) -> Value {
    json!({
        "path": package.path,
        "name": package.name.name,
        "version": package.name.version,
        "output": package.name.output,
        "size": package.size,
        "freed": package.freed,
        "system": package.system,
        "users": package.users,
        "several": package.several,
    })
}

pub fn reasons(closure: &Closure, path: &str) -> Value {
    let Some(reasons) = closure.reasons(path, CHAINS) else {
        return json!({ "chains": [], "more": 0_i32 });
    };

    let chains: Vec<Value> = reasons
        .chains
        .iter()
        .map(|(origin, chain)| reason(origin, chain))
        .collect();

    json!({ "chains": chains, "more": reasons.more })
}

fn reason(origin: &Origin, chain: &[String]) -> Value {
    json!({
        "origin": origin_kind(origin),
        "unit": if let Origin::Unit(unit) = origin { unit } else { "" },
        "option": origin.option().unwrap_or_default(),
        "chain": chain,
    })
}

pub fn builds(builds: &Builds, causes: &BTreeMap<String, BuildCause>) -> Value {
    let rows: Vec<Value> = builds
        .long
        .iter()
        .map(|build| built(build, causes.get(&build.deriver).copied()))
        .collect();

    json!({
        "rows": rows,
        "seconds": builds.total().as_secs(),
        "short": builds.short,
        "short_seconds": builds.short_total.as_secs(),
        "untimed": builds.untimed,
    })
}

fn built(build: &Build, cause: Option<BuildCause>) -> Value {
    let first = build
        .reasons
        .as_ref()
        .and_then(|reasons| reasons.chains.first());

    json!({
        "path": build.path,
        "name": build.name.name,
        "version": build.name.version,
        "seconds": build.took.map(|took| took.as_secs()),
        "has_log": build.has_log,
        "reason": first.map(|(origin, chain)| reason(origin, chain)),
        "cause": match cause {
            Some(BuildCause::Overlay) => "overlay",
            Some(BuildCause::Unfree) => "unfree",
            None => "",
        },
    })
}

pub fn by_hand(packages: &[ByHand]) -> Value {
    packages
        .iter()
        .map(|package| {
            json!({
                "element": package.element,
                "name": package.name.name,
                "version": package.name.version,
                "attr": package.attr,
            })
        })
        .collect()
}

pub const fn origin_kind(origin: &Origin) -> &'static str {
    match origin {
        Origin::SystemPackages => "system-packages",
        Origin::HomePackages => "home-packages",
        Origin::UserPackages => "user-packages",
        Origin::Firmware => "firmware",
        Origin::Unit(_) => "unit",
        Origin::Profile => "profile",
        Origin::System => "system",
    }
}

#[cfg(test)]
mod tests;
