use std::sync::Arc;
use std::thread;

use drakeflake_exec::CancelToken;

use super::*;
use crate::hub::Hub;
use crate::hub::test_support::console_lines;

const QUESTION: &str = "This machine is alpha. Switch it to beta?";

fn asked(act: impl FnOnce(&Hub, CancelToken) + Send) -> (Vec<String>, Result<(), Outcome>) {
    let hub = Arc::new(Hub::default());
    let run = Exclusive::detached(&hub);
    let cancel = run.cancel_token();

    let result = thread::scope(|scope| {
        scope.spawn(|| {
            let is_asked = || {
                let messages = hub.mail().console.take();
                messages
                    .iter()
                    .any(|message| matches!(message, ConsoleMsg::Prompt(Some(_))))
            };

            while !is_asked() {
                thread::sleep(Duration::from_millis(5));
            }

            act(&hub, cancel);
        });

        run.ask(QUESTION.to_owned())
    });

    (console_lines(&hub), result)
}

#[test]
fn only_a_yes_goes_on() {
    let (_, yes) = asked(|hub, _| hub.answer(Answer::Yes));
    assert_eq!(yes, Ok(()));

    let (lines, no) = asked(|hub, _| hub.answer(Answer::No));
    assert_eq!(no, Err(Outcome::Cancelled));
    assert_eq!(lines, ["You answered no, so it stopped there."]);
}

#[test]
fn a_cancel_ends_the_question() {
    let (lines, result) = asked(|_, cancel| cancel.cancel());
    assert_eq!(result, Err(Outcome::Cancelled));
    assert_eq!(lines, ["Cancelled."]);
}

#[test]
fn the_question_says_when_the_other_host_starts() {
    let cases = [
        (Mode::Switch, QUESTION),
        (Mode::Guard, QUESTION),
        (
            Mode::Boot,
            "This machine is alpha. Start it as beta from the next boot on?",
        ),
        (
            Mode::Test,
            "This machine is alpha. Run it as beta until the next boot?",
        ),
    ];

    for (mode, expected) in cases {
        assert_eq!(question("alpha", "beta", mode), expected, "{mode:?}");
    }
}
