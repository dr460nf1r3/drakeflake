use super::*;

#[test]
fn a_newer_search_makes_the_older_one_stale() {
    let evaluation = Evaluation::default();

    let old = evaluation.next_search();
    assert!(evaluation.search_is_current(old));

    let new = evaluation.next_search();
    assert!(!evaluation.search_is_current(old));
    assert!(evaluation.search_is_current(new));
}

#[test]
fn a_newer_reload_cancels_and_supersedes_the_older_one() {
    let evaluation = Evaluation::default();
    let first = CancelToken::new();
    let second = CancelToken::new();

    let older = evaluation.begin_reload(first.clone());
    let newer = evaluation.begin_reload(second.clone());

    assert!(first.is_cancelled());
    assert!(!second.is_cancelled());
    assert!(!evaluation.reload_is_current(older));
    assert_eq!(evaluation.while_reload_is(older, || "posted"), None);
    assert_eq!(
        evaluation.while_reload_is(newer, || "posted"),
        Some("posted")
    );
}
