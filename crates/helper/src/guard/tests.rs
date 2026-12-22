use core::time::Duration;

use super::{Verdict, ask};

const LONG: Duration = Duration::from_secs(30);

#[test]
fn only_a_yes_keeps_the_system() {
    for (typed, verdict) in [
        ("y\n", Verdict::Keep),
        ("n\n", Verdict::GoBack),
        ("\nyes please\ny\n", Verdict::Keep),
        ("", Verdict::NobodyThere),
        ("what\n", Verdict::NobodyThere),
    ] {
        assert_eq!(
            ask(typed.lines().map(str::to_owned), LONG),
            verdict,
            "{typed:?}"
        );
    }
}

#[test]
fn silence_ends_with_the_time() {
    let nobody_types = core::iter::from_fn(|| {
        std::thread::sleep(LONG);
        None
    });

    let verdict = ask(nobody_types, Duration::from_millis(20));

    assert_eq!(verdict, Verdict::TimedOut);
}
