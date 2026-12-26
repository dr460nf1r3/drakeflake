use super::*;
use crate::tests::write_temp;
use crate::{Interval, UnknownInterval, load_from};

#[test]
fn tray_reports_default_on_and_can_be_switched_off() {
    let file = write_temp("[tray]\nlow_space = false\n");
    let mut config = load_from(file.path()).unwrap();

    assert!(config.tray.restart && config.tray.failed_services && config.tray.staged);
    assert!(!config.tray.low_space);

    config.tray.set_report(Report::Staged, Enabled::Off);
    assert!(!config.tray.staged);
    assert_eq!(
        config.tray.check_every(),
        core::time::Duration::from_hours(6)
    );
    config.tray.set_interval(Interval::CheckHours, 12).unwrap();
    config
        .tray
        .set_interval(Interval::CheckHours, 0)
        .unwrap_err();

    let refused = config.tray.set_interval(Interval::HealthMinutes, 61);

    assert_eq!(
        refused.unwrap_err().to_string(),
        "61 is not allowed for health_minutes"
    );
    assert_eq!(
        config.tray.check_every(),
        core::time::Duration::from_hours(12)
    );
    config.tray.health_minutes = 0;
    assert_eq!(
        config.tray.health_every(),
        core::time::Duration::from_mins(1)
    );

    let text = toml::to_string(&config).unwrap();
    assert!(
        text.contains("[tray]") && text.contains("staged = false"),
        "{text}"
    );
}

#[test]
fn each_report_switch_changes_only_its_own_field() {
    type Switch = (&'static str, bool, fn(&mut Tray));

    let cases: [Switch; 12] = [
        ("updates", false, |tray| tray.updates = false),
        ("restart", false, |tray| tray.restart = false),
        ("failed_services", false, |tray| {
            tray.failed_services = false;
        }),
        ("low_space", false, |tray| tray.low_space = false),
        ("staged", false, |tray| tray.staged = false),
        ("new_generation", false, |tray| {
            tray.new_generation = false;
        }),
        ("older_start", false, |tray| tray.older_start = false),
        ("old_generations", false, |tray| {
            tray.old_generations = false;
        }),
        ("vulnerabilities", true, |tray| {
            tray.vulnerabilities = true;
        }),
        ("upgrade", true, |tray| tray.upgrade = true),
        ("watch_flake", true, |tray| tray.watch_flake = true),
        ("remote", true, |tray| tray.remote = true),
    ];

    for (name, value, change) in cases {
        let mut switched = Tray::default();
        switched.set_report(name.parse::<Report>().unwrap(), Enabled::from(value));
        let mut expected = Tray::default();
        change(&mut expected);
        assert_eq!(switched, expected, "{name}");
    }

    assert_eq!(cases.map(|(name, _, _)| name), Report::ALL.map(Report::key));

    for report in Report::ALL {
        assert_eq!(report.key().parse::<Report>(), Ok(report));
        assert_eq!(
            enabled(Tray::default(), report),
            !matches!(
                report,
                Report::Vulnerabilities | Report::Upgrade | Report::WatchFlake | Report::Remote
            )
        );
    }

    assert_eq!("unknown".parse::<Report>(), Err(UnknownReport));
}

#[test]
fn hand_edited_intervals_are_clamped_to_their_range() {
    let file = write_temp("[tray]\ncheck_hours = 1000\nhealth_minutes = 0\n");
    let tray = load_from(file.path()).unwrap().tray;

    assert_eq!(tray.check_every(), core::time::Duration::from_hours(168));
    assert_eq!(tray.health_every(), core::time::Duration::from_mins(1));

    let mut edited = Tray::default();
    for (name, value, accepted) in [
        ("check_hours", 1, true),
        ("check_hours", 168, true),
        ("check_hours", 169, false),
        ("health_minutes", 60, true),
        ("health_minutes", 0, false),
    ] {
        let interval = name.parse::<Interval>().unwrap();

        assert_eq!(
            edited.set_interval(interval, value).is_ok(),
            accepted,
            "{name} = {value}"
        );
    }

    assert_eq!("updates".parse::<Interval>(), Err(UnknownInterval));

    assert_eq!((edited.check_hours, edited.health_minutes), (168, 60));
}

const fn enabled(mut tray: Tray, report: Report) -> bool {
    *tray.switch(report)
}

#[test]
fn unknown_keys_say_what_they_are() {
    assert_eq!(UnknownReport.to_string(), "unknown tray report");
    assert_eq!(UnknownInterval.to_string(), "unknown tray interval");
}
