use std::collections::BTreeSet;

use super::*;
use crate::Config;

#[test]
fn defaults_follow_the_spec() {
    let fleet = Fleet::default();

    assert_eq!(fleet.status_refresh, StatusRefresh::App);
    assert_eq!(fleet.status_every(), Duration::from_mins(5));
    assert_eq!(fleet.status_timeout(), Duration::from_secs(10));
    assert_eq!(fleet.health_timeout(), Duration::from_secs(120));
    assert_eq!(fleet.clamped(FleetNumber::LogLines), 50);
    assert_eq!(fleet.colmena_source, ProgramSource::Path);
}

#[test]
fn fleet_table_reads_every_key() {
    let config: Config = toml::from_str(
        "[fleet]\nstatus_refresh = \"app_tray\"\nstatus_minutes = 15\nstatus_timeout = 30\nhealth_timeout = 300\nlog_lines = 200\ncolmena_source = \"flake_input\"\nnixos_anywhere_source = \"flake_input\"\n",
    )
    .unwrap();

    assert_eq!(
        config.fleet,
        Fleet {
            status_refresh: StatusRefresh::AppTray,
            status_minutes: 15,
            status_timeout: 30,
            health_timeout: 300,
            log_lines: 200,
            colmena_source: ProgramSource::FlakeInput,
            nixos_anywhere_source: ProgramSource::FlakeInput,
            tray_checks: BTreeSet::new(),
            deploy: FleetDeploy::default(),
            bootstrap: FleetBootstrap::default(),
        }
    );
}

#[test]
fn unknown_choices_are_rejected_on_load() {
    for text in [
        "[fleet]\nstatus_refresh = \"sometimes\"\n",
        "[fleet]\ncolmena_source = \"git\"\n",
        "[fleet]\nstatus_minutes = \"five\"\n",
    ] {
        assert!(toml::from_str::<Config>(text).is_err(), "{text}");
    }
}

#[test]
fn choices_round_trip_through_their_names() {
    for refresh in StatusRefresh::ALL {
        assert_eq!(refresh.as_str().parse(), Ok(refresh));
    }

    for source in ProgramSource::ALL {
        assert_eq!(source.as_str().parse(), Ok(source));
    }

    assert_eq!("never".parse::<StatusRefresh>(), Err(UnknownChoice));
    assert_eq!("nix".parse::<ProgramSource>(), Err(UnknownChoice));
}

#[test]
fn numbers_outside_their_range_are_refused() {
    let mut fleet = Fleet::default();

    assert_eq!(
        fleet.set_number(FleetNumber::StatusTimeout, 1),
        Err(FleetOutOfRange {
            number: FleetNumber::StatusTimeout,
            value: 1
        })
    );
    assert_eq!(fleet.set_number(FleetNumber::StatusMinutes, 30), Ok(()));
    assert_eq!(fleet.status_every(), Duration::from_mins(30));
}

#[test]
fn hand_edited_numbers_are_clamped() {
    let fleet = Fleet {
        status_minutes: 0,
        status_timeout: 100_000,
        health_timeout: 1,
        log_lines: 5,
        ..Fleet::default()
    };

    assert_eq!(fleet.status_every(), Duration::from_mins(1));
    assert_eq!(fleet.status_timeout(), Duration::from_secs(120));
    assert_eq!(fleet.health_timeout(), Duration::from_secs(10));
    assert_eq!(fleet.clamped(FleetNumber::LogLines), 10);
}

#[test]
fn saved_fleet_table_reads_back() {
    let config = Config {
        fleet: Fleet {
            status_refresh: StatusRefresh::Page,
            ..Fleet::default()
        },
        ..Config::default()
    };

    let text = toml::to_string_pretty(&config).unwrap();

    assert!(text.contains("[fleet]\nstatus_refresh = \"page\""));
    assert_eq!(toml::from_str::<Config>(&text).unwrap(), config);
}

#[test]
fn tray_checks_are_kept_per_flake_folder() {
    let mut config = Config::default();
    config.fleet.status_refresh = StatusRefresh::AppTray;
    config
        .fleet
        .set_tray_checks("/home/user/my flake", Enabled::On);
    config.fleet.set_tray_checks("/srv/other", Enabled::On);
    config.fleet.set_tray_checks("/srv/other", Enabled::Off);
    config.fleet.set_tray_checks("/srv/third", Enabled::On);

    let text = toml::to_string_pretty(&config).unwrap();

    assert!(
        text.contains("tray_checks = [\n    \"/home/user/my flake\",\n    \"/srv/third\",\n]"),
        "{text}"
    );

    let back: Config = toml::from_str(&text).unwrap();

    assert_eq!(back, config);
    assert_eq!(
        back.fleet.tray_flakes().collect::<Vec<_>>(),
        ["/home/user/my flake", "/srv/third"]
    );
}

#[test]
fn the_tray_checks_no_flake_unless_the_refresh_says_so() {
    let mut fleet = Fleet::default();
    fleet.set_tray_checks("/srv/infra", Enabled::On);

    for refresh in [StatusRefresh::Off, StatusRefresh::Page, StatusRefresh::App] {
        fleet.status_refresh = refresh;
        assert_eq!(fleet.tray_flakes().count(), 0, "{refresh:?}");
    }

    let text = toml::to_string_pretty(&Config::default()).unwrap();

    assert!(
        !text.contains("tray_checks"),
        "an empty list is not written"
    );
}

#[test]
fn tray_checks_must_be_a_list_of_folders() {
    for text in [
        "[fleet]\ntray_checks = \"/srv/infra\"\n",
        "[fleet]\ntray_checks = [1]\n",
    ] {
        assert!(toml::from_str::<Config>(text).is_err(), "{text}");
    }
}
