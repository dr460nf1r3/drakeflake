//! The whole menu, decided once. The trays only draw it.

use std::time::SystemTime;

use drakeflake_open::{OpenRequest, Section};

use crate::fleet::{flake_name, shown};
use crate::specialisations::Specialisations;
use crate::state::{Request, State};

const SWITCH_ICON: &str = "system-switch-user";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuEntry {
    Separator,
    Item(MenuItem),
    Submenu {
        label: String,
        icon: &'static str,
        items: Vec<MenuItem>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuItem {
    pub label: String,
    /// A freedesktop icon name. The macOS menu shows none.
    pub icon: &'static str,
    /// `None` draws the item disabled.
    pub action: Option<Action>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Open(OpenRequest),
    Link(String),
    Tray(Request),
}

impl MenuItem {
    fn new(label: impl Into<String>, icon: &'static str, action: Action) -> Self {
        Self {
            label: label.into(),
            icon,
            action: Some(action),
        }
    }

    fn open(label: impl Into<String>, request: impl Into<OpenRequest>) -> Self {
        let request = request.into();
        let icon = match (request.section, &request.target) {
            (Some(section), _) => icon_of(section),
            (None, Some(_)) => "folder-open",
            (None, None) => "drakeflake",
        };

        Self::new(label, icon, Action::Open(request))
    }
}

/// The icon the page has in the sidebar.
const fn icon_of(section: Section) -> &'static str {
    match section {
        Section::Changes => "document-edit",
        Section::Inputs => "download",
        Section::Generations => "view-history",
        Section::Cleanup => "edit-clear-all",
        Section::Vulnerabilities => "tools-report-bug",
        Section::Upgrade => "arrow-up-double",
        Section::Pulls => "vcs-merge-request",
        Section::Fleet => "network-connect",
        Section::History => "document-revert",
        Section::Log => "dialog-scripts",
    }
}

/// Findings first, each opening its page, then what the tray can do.
#[must_use = "this only builds the menu, the tray shows it"]
pub fn menu(state: &State) -> Vec<MenuEntry> {
    let mut entries: Vec<MenuEntry> = state
        .health
        .findings()
        .into_iter()
        .map(|(label, section)| MenuEntry::Item(MenuItem::open(label, section)))
        .collect();

    entries.extend(fleet(state));
    entries.extend(pulls(state));
    entries.extend(remote(state));
    entries.extend(inputs(state));
    entries.extend(upgrade(state));
    entries.extend(vulnerabilities(state));

    if !entries.is_empty() {
        entries.push(MenuEntry::Separator);
    }

    entries.push(MenuEntry::Item(MenuItem::open(
        "Open DrakeFlake",
        OpenRequest::default(),
    )));
    entries.push(go_to(state));
    entries.extend(targets(state));
    entries.extend(specialisations(&state.specialisations));
    entries.extend([
        MenuEntry::Item(MenuItem {
            label: "Check for Updates Now".to_owned(),
            icon: "view-refresh",
            action: (!state.is_checking()).then_some(Action::Tray(Request::Check)),
        }),
        MenuEntry::Separator,
        MenuEntry::Item(MenuItem::new(
            "Quit",
            "application-exit",
            Action::Tray(Request::Quit),
        )),
    ]);

    entries
}

fn fleet(state: &State) -> Vec<MenuEntry> {
    let mut entries = Vec::new();

    for (folder, flake) in state.fleet.flakes() {
        let name = flake_name(folder);
        let request = fleet_of(state, folder);

        if let Some(failure) = &flake.failure {
            let label = format!("Fleet {name}: not checked: {failure}");
            entries.push(MenuEntry::Item(MenuItem::open(label, request.clone())));
        }

        let count = flake.alerts.node_count();
        let nodes = shown(flake.alerts.lines(), count);

        if count > 1 {
            entries.push(MenuEntry::Submenu {
                label: format!("Fleet {name}: {count} nodes need attention"),
                icon: icon_of(Section::Fleet),
                items: nodes
                    .map(|line| MenuItem::open(line, request.clone()))
                    .collect(),
            });
        } else {
            entries.extend(nodes.map(|line| {
                let label = format!("Fleet {name}: {line}");
                MenuEntry::Item(MenuItem::open(label, request.clone()))
            }));
        }
    }

    entries
}

/// A hive that is no saved target has no page to open, only the window.
fn fleet_of(state: &State, folder: &str) -> OpenRequest {
    let target = state.target_in(folder).map(str::to_owned);

    OpenRequest {
        section: target.is_some().then_some(Section::Fleet),
        target,
        ..OpenRequest::default()
    }
}

fn pulls(state: &State) -> Option<MenuEntry> {
    let mut items: Vec<MenuItem> = state
        .pulls
        .notes()
        .into_iter()
        .map(|note| MenuItem::open(note, Section::Pulls))
        .collect();

    if items.len() > 1 {
        Some(MenuEntry::Submenu {
            label: format!(
                "{} pull requests in your next update",
                state.pulls.waiting.len()
            ),
            icon: icon_of(Section::Pulls),
            items,
        })
    } else {
        items.pop().map(MenuEntry::Item)
    }
}

fn inputs(state: &State) -> Option<MenuEntry> {
    let now = unix_now();

    match state.updates.as_slice() {
        [] => None,
        [only] => Some(MenuEntry::Item(MenuItem::open(
            only.label(now),
            Section::Inputs,
        ))),
        several => {
            let compare = several.iter().map(|update| {
                let label = update.label(now);

                match update.link.clone() {
                    Some(link) => MenuItem::new(label, "vcs-diff", Action::Link(link)),
                    None => MenuItem::open(label, Section::Inputs),
                }
            });

            Some(MenuEntry::Submenu {
                label: format!("{} input updates", several.len()),
                icon: icon_of(Section::Inputs),
                items: core::iter::once(MenuItem::open("Show in DrakeFlake", Section::Inputs))
                    .chain(compare)
                    .collect(),
            })
        }
    }
}

fn remote(state: &State) -> impl Iterator<Item = MenuEntry> {
    state.remote.0.iter().map(|behind| {
        let request = OpenRequest {
            target: behind.target.clone(),
            ..Section::History.into()
        };

        MenuEntry::Item(MenuItem::open(behind.note(), request))
    })
}

fn upgrade(state: &State) -> impl Iterator<Item = MenuEntry> {
    state.upgrade.0.iter().map(|outdated| {
        let request = OpenRequest {
            target: outdated.target.clone(),
            ..Section::Upgrade.into()
        };

        MenuEntry::Item(MenuItem::open(outdated.note(), request))
    })
}

fn vulnerabilities(state: &State) -> Option<MenuEntry> {
    let note = state.vulnerabilities.note()?;

    Some(MenuEntry::Item(MenuItem::open(
        note,
        Section::Vulnerabilities,
    )))
}

fn go_to(state: &State) -> MenuEntry {
    let mut items = vec![
        MenuItem::open("Changes", Section::Changes),
        MenuItem::open("Inputs", Section::Inputs),
        MenuItem::open("Generations", Section::Generations),
        MenuItem::open("Cleanup", Section::Cleanup),
    ];

    let mut hives = state.fleet.flakes();

    if let Some((folder, _)) = hives.next() {
        let request = if hives.next().is_none() {
            fleet_of(state, folder)
        } else {
            Section::Fleet.into()
        };

        items.push(MenuItem::open("Fleet", request));
    }

    items.push(MenuItem::open("Console", Section::Log));

    MenuEntry::Submenu {
        label: "Go To".to_owned(),
        icon: "go-jump",
        items,
    }
}

fn targets(state: &State) -> Option<MenuEntry> {
    (state.targets.len() > 1).then(|| MenuEntry::Submenu {
        label: "Open Target".to_owned(),
        icon: "folder-open",
        items: state
            .targets
            .iter()
            .map(|target| {
                MenuItem::open(
                    &target.name,
                    OpenRequest {
                        target: Some(target.name.clone()),
                        ..OpenRequest::default()
                    },
                )
            })
            .collect(),
    })
}

fn specialisations(found: &Specialisations) -> Option<MenuEntry> {
    let entry = |label: &str, name: &str| {
        let request = OpenRequest {
            specialisation: Some(name.to_owned()),
            ..OpenRequest::default()
        };

        if found.running == name {
            MenuItem {
                label: format!("{label} (running)"),
                icon: SWITCH_ICON,
                action: None,
            }
        } else {
            MenuItem::new(label, SWITCH_ICON, Action::Open(request))
        }
    };

    (!found.names.is_empty()).then(|| MenuEntry::Submenu {
        label: "Specialisation".to_owned(),
        icon: SWITCH_ICON,
        items: core::iter::once(entry("Normal", ""))
            .chain(found.names.iter().map(|name| entry(name, name)))
            .collect(),
    })
}

fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |age| i64::try_from(age.as_secs()).unwrap_or(i64::MAX))
}

#[cfg(test)]
mod tests;
