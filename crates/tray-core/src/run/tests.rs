use core::time::Duration;
use std::time::{Instant, SystemTime};

use super::*;

#[test]
fn the_first_update_check_waits_for_the_login_to_settle() {
    let started = SystemTime::now();
    let settings = drakeflake_config::Tray::default();

    let Due {
        next_check,
        next_health,
        wake,
    } = Schedule {
        started,
        last_check: None,
        last_health: None,
    }
    .due(settings, started);

    assert_eq!(next_check, Some(started + FIRST_CHECK));
    assert_eq!(next_health, started, "health is read at once");
    assert_eq!(wake, started);
}

#[test]
fn later_runs_follow_the_configured_intervals() {
    let started = SystemTime::now();
    let settings = drakeflake_config::Tray {
        check_hours: 2,
        health_minutes: 5,
        ..drakeflake_config::Tray::default()
    };

    let checked = started + Duration::from_mins(3);
    let read = started + Duration::from_mins(4);

    let Due {
        next_check,
        next_health,
        wake,
    } = Schedule {
        started,
        last_check: Some(checked),
        last_health: Some(read),
    }
    .due(settings, read);

    assert_eq!(next_check, Some(checked + Duration::from_hours(2)));
    assert_eq!(next_health, read + Duration::from_mins(5));

    assert_eq!(wake, read + SETTINGS_EVERY);
}

#[test]
fn no_update_check_is_due_when_checks_are_off() {
    let started = SystemTime::now();
    let settings = drakeflake_config::Tray {
        updates: false,
        ..drakeflake_config::Tray::default()
    };

    let read = started + Duration::from_secs(10);

    let Due {
        next_check,
        next_health,
        wake,
    } = Schedule {
        started,
        last_check: None,
        last_health: Some(read),
    }
    .due(settings, read);

    assert_eq!(next_check, None);
    assert_eq!(next_health, read + Duration::from_mins(1));
    assert_eq!(wake, next_health);
}

#[test]
fn a_clock_set_back_does_not_postpone_the_next_check() {
    let now = SystemTime::now();
    let settings = drakeflake_config::Tray {
        check_hours: 2,
        ..drakeflake_config::Tray::default()
    };

    let checked_in_the_future = now + Duration::from_hours(48);

    let Due {
        next_check,
        next_health,
        wake: _,
    } = Schedule {
        started: checked_in_the_future,
        last_check: Some(checked_in_the_future),
        last_health: Some(checked_in_the_future),
    }
    .due(settings, now);

    assert_eq!(next_check, Some(now + Duration::from_hours(2)));
    assert_eq!(next_health, now + Duration::from_mins(1));
}

#[test]
fn time_spent_asleep_counts_toward_the_next_check() {
    let started = SystemTime::now();
    let settings = drakeflake_config::Tray {
        check_hours: 6,
        ..drakeflake_config::Tray::default()
    };

    let after_a_night = started + Duration::from_hours(9);
    let Due {
        next_check,
        next_health: _,
        wake,
    } = Schedule {
        started,
        last_check: Some(started),
        last_health: None,
    }
    .due(settings, after_a_night);

    assert!(next_check.is_some_and(|at| at <= after_a_night));
    assert!(wake <= after_a_night);
}

/// A check that is due while another one runs must not make the loop spin.
#[test]
fn a_running_check_is_polled_at_a_fixed_pace() {
    let now = SystemTime::now();

    assert_eq!(until(now - Duration::from_mins(5), true), RESULT_POLL);
    assert_eq!(until(now + Duration::from_mins(5), true), RESULT_POLL);
    assert_eq!(until(now - Duration::from_mins(5), false), Duration::ZERO);
}

#[test]
fn a_running_check_reads_the_settings_once_a_minute() {
    let loaded = Instant::now();

    let mut settings = Settings::default();
    assert!(settings.stale(loaded));

    settings.loaded = Some(loaded);
    assert!(!settings.stale(loaded + RESULT_POLL));
    assert!(settings.stale(loaded + SETTINGS_EVERY));
}

#[test]
fn switching_the_checks_off_forgets_the_updates_and_that_they_were_checked() {
    let mut running = None;
    let mut current = State {
        updates: vec![crate::tests::update("nixpkgs", None)],
        check: CheckStatus::Done,
        ..State::default()
    };

    forget_updates(&mut running, &mut current);

    assert_eq!(current, State::default());
    assert_eq!(current.summary(), "Checks your flake inputs for updates.");
}

#[test]
fn updates_are_forgotten_only_when_the_checks_go_off() {
    let mut automatic = false;

    assert!(!switched_off(&mut automatic, false), "off from the start");
    assert!(!switched_off(&mut automatic, true));
    assert!(switched_off(&mut automatic, false));
    assert!(
        !switched_off(&mut automatic, false),
        "a manual check may have a result by now"
    );
}
