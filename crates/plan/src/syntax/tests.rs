use super::*;

#[test]
fn a_fast_parser_is_not_waited_for() {
    let first: Duration = pauses().take(4).sum();

    assert!(first < Duration::from_millis(20), "{first:?}");
    assert_eq!(pauses().nth(20), Some(MAX_POLL));
}
