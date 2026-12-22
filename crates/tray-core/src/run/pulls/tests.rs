use super::*;

fn settings(check: PullCheck) -> PullRequests {
    PullRequests {
        check,
        ..PullRequests::default()
    }
}

#[test]
fn only_the_tray_choice_starts_rounds() {
    let mut rounds = PullRounds::new(&Nix::system());
    let started = SystemTime::now();

    assert_eq!(
        rounds.next(started, &settings(PullCheck::App), started),
        None
    );
    assert_eq!(
        rounds.next(started, &settings(PullCheck::AppTray), started),
        Some(started + FIRST_CHECK)
    );

    rounds.last = Some(started);

    assert_eq!(
        rounds.next(started, &settings(PullCheck::AppTray), started),
        Some(started + READ_EVERY)
    );
}

#[test]
fn github_is_asked_once_per_interval() {
    let mut rounds = PullRounds::new(&Nix::system());
    let now = SystemTime::now();
    let settings = settings(PullCheck::AppTray);

    assert_eq!(rounds.may_ask(&settings, now), Ask::WhenDue);

    rounds.asked = Some(now);

    assert_eq!(rounds.may_ask(&settings, now + READ_EVERY), Ask::Never);
    assert_eq!(
        rounds.may_ask(&settings, now + settings.every()),
        Ask::WhenDue
    );
}
