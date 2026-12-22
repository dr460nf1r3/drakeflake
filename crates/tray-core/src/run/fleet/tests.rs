use core::time::Duration;

use drakeflake_config::{Enabled, Fleet, StatusRefresh};

use super::*;

fn watching(refresh: StatusRefresh) -> Fleet {
    let mut fleet = Fleet {
        status_refresh: refresh,
        status_minutes: 7,
        ..Fleet::default()
    };

    fleet.set_tray_checks("/srv/infra", Enabled::On);
    fleet
}

#[test]
fn no_round_is_due_while_the_switch_or_the_mode_is_off() {
    let rounds = FleetRounds::new(&Nix::system());
    let now = SystemTime::now();

    assert_eq!(rounds.next(now, &watching(StatusRefresh::App), now), None);
    assert_eq!(rounds.next(now, &Fleet::default(), now), None);

    let no_flake = Fleet {
        status_refresh: StatusRefresh::AppTray,
        ..Fleet::default()
    };

    assert_eq!(rounds.next(now, &no_flake, now), None);
}

#[test]
fn rounds_follow_the_fleet_interval_after_the_first_wait() {
    let mut rounds = FleetRounds::new(&Nix::system());
    let started = SystemTime::now();
    let fleet = watching(StatusRefresh::AppTray);

    assert_eq!(
        rounds.next(started, &fleet, started),
        Some(started + FIRST_CHECK)
    );

    let checked = started + Duration::from_mins(3);
    rounds.last = Some(checked);

    assert_eq!(
        rounds.next(started, &fleet, checked),
        Some(checked + Duration::from_mins(7))
    );
}

/// The result of a round that was still running would bring back what the switch just cleared.
#[test]
fn turning_the_checks_off_stops_the_running_round() {
    let nix = Nix::system();
    let mut rounds = FleetRounds::new(&nix);
    let (stopped, seen) = std::sync::mpsc::channel();

    rounds.running = Some(Worker::named("fleet-check", &nix, move |worker| {
        while !worker.is_cancelled() {
            std::thread::sleep(Duration::from_millis(5));
        }

        stopped.send(()).unwrap();
        Round::from([])
    }));

    let mut shown = FleetState::default();
    let notify = |_: &str, _: &str| panic!("nothing is news");

    assert!(!rounds.step(Fleet::default(), None, &mut shown, &notify));
    assert!(!rounds.is_running());
    seen.recv_timeout(Duration::from_secs(10)).unwrap();
}

#[test]
fn turning_the_checks_off_clears_what_the_tray_shows() {
    let mut rounds = FleetRounds::new(&Nix::system());
    let mut shown = FleetState::default().after(Round::from([(
        "/srv/infra".to_owned(),
        Err(drakeflake_evaluate::FleetProblem::Missing),
    )]));

    let notify = |_: &str, _: &str| panic!("nothing is news");

    assert!(rounds.step(Fleet::default(), None, &mut shown, &notify));
    assert!(shown.is_empty());
    assert!(!rounds.step(Fleet::default(), None, &mut shown, &notify));
    assert!(!rounds.is_running(), "no round starts without a flake");
}
