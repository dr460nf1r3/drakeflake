use super::*;

#[test]
fn a_change_waits_for_another_evaluation_to_end() {
    let mut answers = [Attempt::Busy, Attempt::Busy, Attempt::Done].into_iter();

    until_done(Duration::ZERO, || Ok(answers.next().unwrap())).unwrap();

    assert_eq!(answers.next(), None);
}
