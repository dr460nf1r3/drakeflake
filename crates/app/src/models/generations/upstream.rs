use std::time::UNIX_EPOCH;

use drakeflake_git::{Distance, Head, RepositoryError};
use serde_json::{Value, json};

use crate::hub::HubError;
use crate::hub::gitsync::{Followable, Synced};

const SHORT_HASH: usize = 7;

/// The checked out branch and the branch it follows on the git remote.
#[derive(Default)]
pub struct Followed {
    status: Option<Followable>,
    /// Why the last fetch or pull did not work.
    problem: String,
    flake: Option<String>,
}

impl Followed {
    pub fn arrived(&mut self, found: Followable, flake: Option<String>) {
        self.status = Some(found);

        // Without a target the flake is still loading, which may be the same one.
        if flake.is_some() && flake != self.flake {
            self.problem.clear();
            self.flake = flake;
        }
    }

    pub fn stopped(&mut self, reason: String) {
        self.problem = reason;
    }

    pub fn started(&mut self, result: Result<(), HubError>) {
        self.problem = result
            .err()
            .map_or_else(String::new, |error| error.to_string());
    }

    pub fn problem(&self) -> String {
        self.problem.clone()
    }

    pub fn behind(&self) -> i32 {
        let Some(Followable::Repository(Ok(Synced {
            checkout,
            incoming: _,
        }))) = &self.status
        else {
            return 0;
        };

        distance(&checkout.head).map_or(0, |distance| {
            i32::try_from(distance.behind).unwrap_or(i32::MAX)
        })
    }

    /// Its `state` is empty until git answered.
    pub fn value(&self) -> Value {
        match &self.status {
            None => json!({ "state": "" }),
            Some(Followable::NotLocal) => json!({ "state": "remote" }),
            Some(Followable::Repository(Err(RepositoryError::NoRepository))) => {
                json!({ "state": "none" })
            }
            Some(Followable::Repository(Err(error))) => {
                json!({ "state": "error", "error": error.to_string() })
            }
            Some(Followable::Repository(Ok(synced))) => synced_value(synced),
        }
    }
}

fn distance(head: &Head) -> Option<Distance> {
    match head {
        Head::Branch { name: _, upstream } => upstream.as_ref()?.distance,
        Head::Detached => None,
    }
}

fn synced_value(Synced { checkout, incoming }: &Synced) -> Value {
    let distance = distance(&checkout.head);

    let (state, branch, upstream) = match &checkout.head {
        Head::Detached => ("detached", "", ""),
        Head::Branch {
            name,
            upstream: None,
        } => ("local", name.as_str(), ""),
        Head::Branch {
            name,
            upstream: Some(upstream),
        } => (
            distance.map_or("unfetched", state_of),
            name.as_str(),
            upstream.name.as_str(),
        ),
    };

    let fetched = checkout
        .fetched
        .and_then(|at| at.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |since| since.as_secs());

    let commits: Value = incoming
        .iter()
        .map(|commit| {
            json!({
                "short": commit.hash.get(..SHORT_HASH),
                "subject": commit.subject,
                "date": commit.date,
            })
        })
        .collect();

    json!({
        "state": state,
        "branch": branch,
        "upstream": upstream,
        "ahead": distance.map_or(0, |distance| distance.ahead),
        "behind": distance.map_or(0, |distance| distance.behind),
        "changed": checkout.changed,
        "folder": checkout.folder,
        "fetched": fetched,
        "commits": commits,
    })
}

const fn state_of(Distance { ahead, behind }: Distance) -> &'static str {
    match (ahead, behind) {
        (0, 0) => "same",
        (_, 0) => "ahead",
        (0, _) => "behind",
        (_, _) => "diverged",
    }
}

#[cfg(test)]
mod tests;
