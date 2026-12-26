//! The interface of every model as QML sees it, checked in under `tests/recorded`.
//! `tests/FakeModel.qml` compares the fakes of the QML tests with it.

mod interface;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use drakeflake_closure::Difference;
use drakeflake_fleet::{Finding, Space, UnitChanges};
use drakeflake_impact::{FirewallChange, Impact, Port};
use interface::Interface;
use serde_json::{Value, json};

use crate::hub::editor::Location;
use crate::hub::explain::Explained;
use crate::hub::package_policy::{ByHand, Cause, Kind, Problem};

const UPDATE: &str = "scripts/record-models.sh";

/// Compares the model in `models/<source>.rs` with its recording, or writes it for `UPDATE`.
/// A member that has several forms gets one example of each.
pub fn check(source: &str, examples: &[(&str, Value)]) {
    let interface = Interface::read(source);
    let mut shapes: BTreeMap<&str, Vec<&Value>> = BTreeMap::new();

    for (member, example) in examples {
        shapes.entry(member).or_default().push(example);
    }

    let given: BTreeSet<&str> = shapes.keys().copied().collect();
    let wanted = interface.json_members();
    let missing: Vec<_> = wanted.difference(&given).collect();
    let unknown: Vec<_> = given.difference(&wanted).collect();

    assert!(
        missing.is_empty() && unknown.is_empty(),
        "the examples of {} do not fit its interface: {missing:?} have none, {unknown:?} return no JSON",
        interface.name
    );

    let file = folder().join(format!("{}.json", interface.name));
    let recording = json!({
        "properties": interface.properties,
        "slots": interface.slots,
        "signals": interface.signals,
        "examples": shapes,
    });

    let text = format!("{recording:#}\n");

    if updating() {
        fs::write(&file, text).unwrap();
    } else {
        assert!(
            fs::read_to_string(&file).is_ok_and(|recorded| recorded == text),
            "QML sees another {} than the one recorded in tests/recorded. Run {UPDATE}, then \
             scripts/qmltest.sh, which names the fakes to change",
            interface.name
        );
    }
}

/// `value` with `/flake` in place of a temporary folder.
pub fn moved(value: &Value, from: &Path) -> Value {
    let text = value.to_string().replace(from.to_str().unwrap(), "/flake");
    serde_json::from_str(&text).unwrap()
}

/// What three pages show, so each of them records all of it.
pub fn impact(firewall: Option<FirewallChange>) -> Impact {
    let space = Space { need: 2, free: 1 };
    let unit = |name: &str| vec![name.parse().unwrap()];

    Impact {
        same: false,
        findings: vec![
            Finding::StoreFull(space),
            Finding::Reboot,
            Finding::MissingSource {
                container: "web".to_owned(),
                path: "/srv/web".to_owned(),
            },
        ],
        firewall,
        removed_users: vec!["bob".to_owned()],
        units: UnitChanges {
            stop: unit("cups.service"),
            restart: unit("display-manager.service"),
            reload: unit("dbus.service"),
            start: unit("container@web.service"),
            kept: unit("sshd.service"),
        },
        packages: vec![Difference {
            name: "zlib".to_owned(),
            old: vec!["1.2".to_owned()],
            new: vec!["1.3".to_owned()],
            old_size: 1,
            new_size: 2,
        }],
        old_size: 1,
        new_size: 2,
    }
}

/// What the Console and the staged checks show. The last one lacks what may be missing.
pub fn explained() -> Vec<Explained> {
    problems()
        .into_iter()
        .map(|problem| Explained {
            key: "refused",
            names: vec!["git-2.51.0".to_owned()],
            places: vec![location()],
            lines: vec!["CVE-2026-0001".to_owned()],
            packages: vec!["git".into()],
            status: Some(403),
            free_bytes: Some(1),
            problem: Some(problem),
            ..Explained::default()
        })
        .chain([Explained::default()])
        .collect()
}

pub fn location() -> Location {
    Location {
        file: "/flake/own.nix".into(),
        line: 3,
        display: "own.nix".to_owned(),
        local: true,
    }
}

pub fn problems() -> Vec<Problem> {
    let full = Problem {
        attr: "git".into(),
        kind: Kind::Insecure,
        name: "git-2.51.0".to_owned(),
        also: vec!["steam".to_owned()],
        vulnerabilities: vec!["CVE-2026-0001".to_owned()],
        mergeable: true,
        every: true,
        by_hand: Some(ByHand {
            cause: Cause::Defined,
            files: vec!["own.nix".to_owned()],
            line: "nixpkgs.config.permittedInsecurePackages = [ \"git-2.51.0\" ];".to_owned(),
        }),
    };

    vec![
        full.clone(),
        Problem {
            by_hand: None,
            ..full
        },
    ]
}

pub fn ports() -> FirewallChange {
    let port = |ports: &str| Port {
        ports: ports.to_owned(),
        protocol: "tcp",
        interface: None,
    };

    FirewallChange::Ports {
        opened: vec![port("22")],
        closed: vec![port("80")],
    }
}

#[test]
fn each_model_is_recorded_and_nothing_else() {
    let models: BTreeSet<String> = interface::sources()
        .iter()
        .map(|source| format!("{}.json", Interface::read(source).name))
        .collect();

    let recorded: BTreeSet<String> = fs::read_dir(folder())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();

    if updating() {
        for stale in recorded.difference(&models) {
            fs::remove_file(folder().join(stale)).unwrap();
        }
    } else {
        assert_eq!(models, recorded, "run {UPDATE}");
    }
}

fn updating() -> bool {
    std::env::var_os("DRAKEFLAKE_RECORD").is_some()
}

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/recorded")
}
