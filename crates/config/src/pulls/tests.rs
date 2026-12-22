use super::*;

#[test]
fn a_hand_edited_interval_stays_in_range() {
    let every = |check_minutes| {
        PullRequests {
            check_minutes,
            ..PullRequests::default()
        }
        .every()
    };

    assert_eq!(every(0), Duration::from_mins(15));
    assert_eq!(every(60), Duration::from_hours(1));
    assert_eq!(every(u32::MAX), Duration::from_hours(24));
}

#[test]
fn a_refused_interval_changes_nothing() {
    let mut settings = PullRequests::default();

    assert_eq!(settings.set_minutes(14), Err(BadPullSetting::Minutes));
    assert_eq!(settings, PullRequests::default());
}
