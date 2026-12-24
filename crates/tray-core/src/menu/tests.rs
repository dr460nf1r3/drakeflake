use std::collections::BTreeMap;
use std::path::PathBuf;

use drakeflake_fleet::{Alerts, Observed, Reach, parse_nodes};
use drakeflake_pulls::Arrival;

use super::*;
use crate::fleet::{Checked, FleetState};
use crate::health::Health;
use crate::pulls::PullsState;
use crate::remote::{Behind, Remote};
use crate::state::{CheckStatus, SavedFlake};
use crate::tests::update;
use crate::upgrade::{Outdated, Upgrade};
use crate::vulnerabilities::Vulnerabilities;

const NODES: &str = r#"{"alpha":{"targetHost":"192.0.2.10"},"beta":{"targetHost":"192.0.2.11"}}"#;

fn hive(folder: &str, offline: &[&str]) -> FleetState {
    let nodes = parse_nodes(NODES).unwrap();
    let reach: BTreeMap<String, Reach> = offline
        .iter()
        .map(|name| ((*name).to_owned(), Reach::Offline(None)))
        .collect();

    let checked = Checked {
        nodes: nodes.len(),
        alerts: Alerts::of(Observed {
            nodes: &nodes,
            reach: &reach,
            expected: None,
        }),
    };

    FleetState::default().after(BTreeMap::from([(folder.to_owned(), Ok(checked))]))
}

fn saved(name: &str, folder: &str) -> SavedFlake {
    SavedFlake {
        name: name.to_owned(),
        folder: Some(PathBuf::from(folder)),
    }
}

fn arrival(input: &str) -> Arrival {
    Arrival {
        pull: "nixpkgs #1".to_owned(),
        branch: "nixos-unstable".to_owned(),
        input: input.to_owned(),
    }
}

/// Each line as `label -> what it does`, with the lines of a submenu below it.
fn drawn(state: &State) -> Vec<String> {
    let line = |indent: &str, item: MenuItem| {
        assert_ne!(item.icon, "", "{} has no icon", item.label);

        let does = match item.action {
            None => "nothing".to_owned(),
            Some(Action::Link(url)) => url,
            Some(Action::Tray(request)) => format!("{request:?}"),
            Some(Action::Open(OpenRequest {
                section,
                target,
                specialisation,
                token,
            })) => {
                assert_eq!(token, None);
                let section = section.map_or("window", Section::as_str);

                if let Some(name) = specialisation {
                    return format!("{indent}{} -> {section} offers {name:?}", item.label);
                }

                target.map_or_else(
                    || section.to_owned(),
                    |target| format!("{section} of {target}"),
                )
            }
        };

        format!("{indent}{} -> {does}", item.label)
    };

    let mut lines = Vec::new();

    for entry in menu(state) {
        match entry {
            MenuEntry::Separator => lines.push("---".to_owned()),
            MenuEntry::Item(item) => lines.push(line("", item)),
            MenuEntry::Submenu { label, icon, items } => {
                assert_ne!(icon, "", "{label} has no icon");
                lines.push(label);
                lines.extend(items.into_iter().map(|item| line("  ", item)));
            }
        }
    }

    lines
}

#[test]
fn without_findings_only_the_fixed_entries_are_left() {
    let state = State {
        check: CheckStatus::Running,
        targets: vec![saved("nixos", "/etc/nixos")],
        ..State::default()
    };

    assert_eq!(
        drawn(&state),
        [
            "Open DrakeFlake -> window",
            "Go To",
            "  Changes -> changes",
            "  Inputs -> inputs",
            "  Generations -> generations",
            "  Cleanup -> cleanup",
            "  Console -> log",
            "Check for Updates Now -> nothing",
            "---",
            "Quit -> Quit",
        ]
    );
}

#[test]
fn single_findings_open_their_page() {
    let state = State {
        updates: vec![update("nixpkgs", Some("https://cmp"))],
        health: Health {
            restart_needed: true,
            staged: 1,
            failed_units: vec!["nginx.service".to_owned()],
            low_space: Some(1 << 30_u32),
            changed_elsewhere: true,
            old_generations: 12,
        },
        fleet: hive("/srv/infra", &["beta"]),
        pulls: PullsState {
            waiting: vec![arrival("nixpkgs")],
        },
        remote: Remote(vec![Behind {
            target: Some("Servers".to_owned()),
            upstream: "origin/main".to_owned(),
            commits: 1,
        }]),
        upgrade: Upgrade(vec![Outdated {
            target: Some("Servers".to_owned()),
            settings: 2,
        }]),
        vulnerabilities: Vulnerabilities {
            needs_first_scan: true,
            ..Vulnerabilities::default()
        },
        targets: vec![saved("nixos", "/etc/nixos"), saved("Servers", "/srv/infra")],
        ..State::default()
    };

    let lines = drawn(&state);

    assert_eq!(
        lines[..13],
        [
            "Restart to finish the update (new kernel) -> generations",
            "Failed services: nginx.service -> log",
            "Low disk space: 1.0 GiB free for Nix -> cleanup",
            "The system was changed outside DrakeFlake -> generations",
            "12 old generations can be cleaned up -> cleanup",
            "1 change staged in DrakeFlake, not applied -> changes",
            "Fleet infra: beta: offline -> fleet of Servers",
            "Pull request nixpkgs #1: update nixpkgs to get it -> pulls",
            "Servers: 1 new commit on origin/main -> history of Servers",
            "nixpkgs -> inputs",
            "Servers: 2 settings to change for the newest inputs -> upgrade of Servers",
            "Vulnerabilities: scan once in DrakeFlake to start -> vulnerabilities",
            "---",
        ]
    );

    for expected in [
        "  Fleet -> fleet of Servers",
        "  Servers -> window of Servers",
        "Check for Updates Now -> Check",
    ] {
        assert!(lines.contains(&expected.to_owned()), "{lines:#?}");
    }
}

#[test]
fn long_lists_become_submenus_with_a_count() {
    let state = State {
        updates: vec![
            update("nixpkgs", Some("https://cmp")),
            update("local", None),
        ],
        fleet: hive("/srv/infra", &["alpha", "beta"]),
        pulls: PullsState {
            waiting: vec![arrival("nixpkgs"), arrival("tool")],
        },
        ..State::default()
    };

    assert_eq!(
        drawn(&state)[..11],
        [
            "Fleet infra: 2 nodes need attention",
            "  alpha: offline -> window",
            "  beta: offline -> window",
            "2 pull requests in your next update",
            "  Pull request nixpkgs #1: update nixpkgs to get it -> pulls",
            "  Pull request nixpkgs #1: update tool to get it -> pulls",
            "2 input updates",
            "  Show in DrakeFlake -> inputs",
            "  nixpkgs -> https://cmp",
            "  local -> inputs",
            "---",
        ]
    );
}

#[test]
fn specialisations_open_their_dialog_and_the_running_one_does_nothing() {
    let shown = |running: &str| {
        let state = State {
            specialisations: Specialisations {
                names: vec!["gaming".to_owned(), "on-battery".to_owned()],
                running: running.to_owned(),
            },
            ..State::default()
        };

        let lines = drawn(&state);
        let from = lines.iter().position(|line| line == "Specialisation");

        lines[from.unwrap()..][1..4].to_vec()
    };

    assert_eq!(
        shown(""),
        [
            "  Normal (running) -> nothing",
            "  gaming -> window offers \"gaming\"",
            "  on-battery -> window offers \"on-battery\"",
        ]
    );
    assert_eq!(
        shown("gaming")[..2],
        [
            "  Normal -> window offers \"\"",
            "  gaming (running) -> nothing",
        ]
    );
}

#[test]
fn a_page_has_the_same_icon_as_in_the_sidebar() {
    let sections = include_str!("../../../../src/qml/main/sections.js");

    for section in Section::ALL {
        let name = format!("name: \"{}\",", section.as_str());
        let (_, entry) = sections.split_once(&name).unwrap();
        let (_, icon) = entry.split_once("icon: \"").unwrap();

        assert!(
            icon.starts_with(&format!("{}\"", icon_of(section))),
            "{section:?}"
        );
    }
}
