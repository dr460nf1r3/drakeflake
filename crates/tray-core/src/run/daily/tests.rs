use core::cell::RefCell;
use std::time::Instant;

use super::*;

#[expect(clippy::unnecessary_wraps, reason = "a check may also have no answer")]
fn asked(_: &Nix, _: &Config, ask: Ask) -> Option<Checked<u8>> {
    Some(Checked {
        state: 3,
        news: (ask == Ask::WhenDue).then(|| ("News".to_owned(), "3 of them".to_owned())),
        tried: ask == Ask::WhenDue,
    })
}

fn finish(rounds: &mut Daily<u8>, next: Option<SystemTime>, shown: &mut u8) -> Vec<String> {
    let told = RefCell::new(Vec::new());
    let notify = |title: &str, _: &str| told.borrow_mut().push(title.to_owned());
    let deadline = Instant::now() + Duration::from_secs(10);

    rounds.step(&Config::default(), next, shown, &notify);

    while rounds.is_running() {
        assert!(Instant::now() < deadline, "the check never ends");
        std::thread::sleep(Duration::from_millis(5));
        rounds.step(&Config::default(), next, shown, &notify);
    }

    told.into_inner()
}

#[test]
fn the_expensive_part_runs_once_a_day_and_the_result_is_read_again() {
    let mut rounds = Daily::new(&Nix::system(), "test-check", |_| DAY, asked);
    let now = SystemTime::now();
    let mut shown = 0;

    assert_eq!(rounds.next(false, now, now), None);
    assert_eq!(rounds.next(true, now, now), Some(now + FIRST_CHECK));

    assert_eq!(finish(&mut rounds, Some(now), &mut shown), ["News"]);
    assert_eq!(shown, 3);

    let last = rounds.last.unwrap();
    assert_eq!(rounds.next(true, now, last), Some(last + READ_EVERY));

    let again = finish(&mut rounds, Some(now), &mut shown);
    assert_eq!(again, Vec::<String>::new());
    assert_eq!(rounds.may_ask(last + DAY + READ_EVERY, DAY), Ask::WhenDue);
}

#[test]
fn turning_it_off_clears_the_result() {
    let mut rounds = Daily::new(&Nix::system(), "test-check", |_| DAY, asked);
    let mut shown = 3;

    assert!(rounds.step(&Config::default(), None, &mut shown, &|_, _| {}));
    assert_eq!(shown, 0);
}

#[test]
fn a_check_without_an_answer_keeps_what_is_shown() {
    let mut rounds: Daily<u8> = Daily::new(&Nix::system(), "test-check", |_| DAY, |_, _, _| None);
    let mut shown = 3;

    assert_eq!(
        finish(&mut rounds, Some(SystemTime::now()), &mut shown),
        Vec::<String>::new()
    );
    assert_eq!(shown, 3);
}
