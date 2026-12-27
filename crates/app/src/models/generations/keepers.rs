use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_closure::{
    Cleanup, ClosureError, DevShells, Holder, Keeper, Keepers, Link, Reach, Retention, Store,
    StoreName, number,
};
use serde_json::{Value, json};

use crate::hub::cleanup::now;
use crate::hub::keepers::LinkChange;
use crate::hub::{Reply, Request, Ticket};

#[derive(Default)]
pub struct Kept {
    found: Option<(Keepers, Reach)>,
    request: Request,
    value: Value,
}

impl Kept {
    pub fn arrived(&mut self, reply: Reply<(Keepers, Reach), ClosureError>) {
        match self.request.settle(reply).map(|((), found)| found) {
            Some(Ok((keepers, reach))) => {
                self.value = json!({
                    "rows": rows(&keepers),
                    "unused": keepers.unused(),
                    "nh": matches!(reach, Reach::Nh { spared: _ }),
                    "error": "",
                });
                self.found = Some((keepers, reach));
            }
            Some(Err(error)) => {
                self.value = json!({ "rows": [], "error": error.to_string() });
                self.found = None;
            }
            None => {}
        }
    }

    pub fn start(&mut self, ticket: Ticket) {
        self.request.ask((), ticket);
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub const fn is_loading(&self) -> bool {
        self.request.is_running()
    }

    pub const fn value(&self) -> &Value {
        &self.value
    }

    /// The store was changed, so the next load reads all of it.
    pub fn forget(&mut self) {
        self.found = None;
    }

    pub fn store(&self) -> Option<Arc<Store>> {
        self.found.as_ref().map(|(keepers, _)| keepers.store())
    }

    pub fn change(&self, id: &str, action: &str) -> Option<(LinkChange, Arc<Store>)> {
        let (keepers, _) = self.found.as_ref()?;
        let keeper = keepers
            .list()
            .iter()
            .find(|keeper| holder_id(&keeper.holder) == id)?;

        let change = match action {
            "keep" => LinkChange::Pin(pinnable(keeper).map(str::to_owned).collect()),
            "release" => LinkChange::Remove(pins_of(keepers, keeper)),
            "remove" if is_removable(&keeper.holder) => {
                LinkChange::Remove(keeper.links.iter().map(|link| link.path.clone()).collect())
            }
            _ => return None,
        };

        Some((change, keepers.store()))
    }

    pub fn preview(&self, keep: i32, days: i32, shells: DevShells) -> Value {
        let (Some((keepers, reach)), Ok(keep), Ok(days)) =
            (&self.found, u32::try_from(keep), u32::try_from(days))
        else {
            return Value::Null;
        };

        let preview = keepers.preview(&Cleanup {
            reach: reach.clone(),
            retention: Retention { keep, days },
            shells,
            now: now(),
        });

        let parts: Vec<Value> = preview
            .parts
            .iter()
            .map(|(holder, links)| {
                let mut numbers: Vec<u32> = links.iter().copied().filter_map(number).collect();
                numbers.sort_unstable();

                json!({
                    "kind": kind(holder),
                    "path": path(holder).to_string_lossy(),
                    "count": links.len(),
                    "generations": if matches!(holder, Holder::Profile(_)) { numbers } else { Vec::new() },
                })
            })
            .collect();

        json!({ "parts": parts, "freed": preview.freed, "keep": preview.keep })
    }
}

pub const fn dev_shells(keep: bool) -> DevShells {
    if keep {
        DevShells::Keep
    } else {
        DevShells::Clean
    }
}

fn rows(keepers: &Keepers) -> Vec<Value> {
    let pinned: HashSet<&str> = targets(keepers, |holder| matches!(holder, Holder::Pin(_)));
    let shown = targets(keepers, |holder| {
        !matches!(holder, Holder::Pin(_) | Holder::Running)
    });

    keepers
        .list()
        .iter()
        // A kept path whose own link is still there is marked on that row.
        .filter(|keeper| {
            !(matches!(keeper.holder, Holder::Pin(_))
                && keeper
                    .links
                    .iter()
                    .all(|link| shown.contains(link.target.as_str())))
        })
        .map(|keeper| {
            let mut kept = pinnable(keeper).peekable();

            json!({
                "id": holder_id(&keeper.holder),
                "kind": kind(&keeper.holder),
                "path": path(&keeper.holder).to_string_lossy(),
                "name": first_name(keeper),
                "count": keeper.links.len(),
                "freed": keeper.alone,
                "changed": keeper.links.iter().filter_map(|link| link.modified).max(),
                "kept": kept.peek().is_some() && kept.all(|target| pinned.contains(target)),
                "removable": is_removable(&keeper.holder),
            })
        })
        .collect()
}

fn targets(keepers: &Keepers, wanted: impl Fn(&Holder) -> bool) -> HashSet<&str> {
    keepers
        .list()
        .iter()
        .filter(|keeper| wanted(&keeper.holder))
        .flat_map(|keeper| &keeper.links)
        .map(|link| link.target.as_str())
        .collect()
}

/// Nix would build a derivation instead of only linking it.
fn pinnable(keeper: &Keeper) -> impl Iterator<Item = &str> {
    keeper
        .links
        .iter()
        .map(|link| link.target.as_str())
        .filter(|target| Path::new(target).extension().is_none_or(|end| end != "drv"))
}

fn pins_of(keepers: &Keepers, keeper: &Keeper) -> Vec<PathBuf> {
    keepers
        .list()
        .iter()
        .filter(|other| matches!(other.holder, Holder::Pin(_)))
        .flat_map(|pin| &pin.links)
        .filter(|pin| pinnable(keeper).any(|target| target == pin.target))
        .map(|pin| pin.path.clone())
        .collect()
}

const fn is_removable(holder: &Holder) -> bool {
    matches!(holder, Holder::DevShell(_) | Holder::Result(_))
}

fn holder_id(holder: &Holder) -> String {
    format!("{}:{}", kind(holder), path(holder).display())
}

const fn kind(holder: &Holder) -> &'static str {
    match holder {
        Holder::Profile(_) => "profile",
        Holder::DevShell(_) => "shell",
        Holder::Result(_) => "result",
        Holder::Pin(_) => "pin",
        Holder::Tried => "tried",
        Holder::Other(_) => "other",
        Holder::Running => "running",
    }
}

fn path(holder: &Holder) -> &Path {
    match holder {
        Holder::Profile(path)
        | Holder::DevShell(path)
        | Holder::Result(path)
        | Holder::Pin(path)
        | Holder::Other(path) => path,
        Holder::Tried | Holder::Running => Path::new(""),
    }
}

fn first_name(keeper: &Keeper) -> String {
    keeper
        .links
        .first()
        .map(|link: &Link| StoreName::of(&link.target).name)
        .unwrap_or_default()
}

#[cfg(test)]
pub mod tests;
