mod recorded;

use std::path::Path;

use drakeflake_flake::{SystemKind, Target};

use super::*;
use crate::hub::Ticket;
use crate::hub::test_support::{hub_with, local_target};

fn model_for(kind: SystemKind) -> VulnerabilityModel {
    VulnerabilityModel {
        hub: hub_with(Some(Target {
            kind,
            ..local_target(Path::new("/etc/nixos"))
        })),
        ..VulnerabilityModel::default()
    }
}

fn scan_ends(model: &mut VulnerabilityModel, kind: SystemKind) {
    let report = Report {
        system: "/nix/store/x-system".into(),
        scanned_at: 7,
        packages: Vec::new(),
    };

    let reply = model.request.pretend((), Ok(Scan { kind, report }));
    model.handle(VulnerabilitiesMsg::Scanned(reply));
}

#[test]
fn a_scan_goes_on_when_another_target_loads() {
    let mut model = model_for(SystemKind::NixOs);
    scan_ends(&mut model, SystemKind::NixOs);
    model.request.ask((), Ticket::default());

    model.handle(VulnerabilitiesMsg::Reset);

    assert!(model.scanning());
    assert_eq!(model.scanned_at(), 0);
}

#[test]
fn a_home_does_not_show_the_scan_of_the_system() {
    let mut home = model_for(SystemKind::Home);
    scan_ends(&mut home, SystemKind::NixOs);
    assert!(!home.scanning());
    assert_eq!(home.scanned_at(), 0);

    scan_ends(&mut home, SystemKind::Home);
    assert_eq!(home.scanned_at(), 7);
}
