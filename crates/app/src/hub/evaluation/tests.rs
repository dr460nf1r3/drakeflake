use super::*;

#[test]
fn the_first_request_starts_a_worker_and_later_ones_reach_it() {
    let queue = Queue::<u32>::default();

    let receiver = queue.send_or_start(1).expect("no worker yet");
    assert!(queue.send_or_start(2).is_none());
    assert_eq!(receiver.try_iter().collect::<Vec<_>>(), vec![1, 2]);
}

#[test]
fn a_worker_that_is_gone_is_replaced_without_losing_the_request() {
    let queue = Queue::<u32>::default();

    drop(queue.send_or_start(1));
    let receiver = queue.send_or_start(2).expect("the worker was dropped");
    assert_eq!(receiver.try_iter().collect::<Vec<_>>(), vec![2]);
}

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
fn an_item_sent_while_the_worker_retires_is_still_handled() {
    let queue = Queue::<u32>::default();
    let receiver = queue.send_or_start(1).expect("no worker yet");
    assert_eq!(receiver.try_recv().ok(), Some(1));

    assert!(queue.send_or_start(2).is_none());
    assert_eq!(queue.retire(&receiver), Some(2));

    assert_eq!(queue.retire(&receiver), None);
    let next = queue
        .send_or_start(3)
        .expect("the retired worker left the slot empty");

    assert_eq!(next.try_iter().collect::<Vec<_>>(), vec![3]);
}

#[test]
fn an_idle_worker_retires_and_the_next_request_starts_a_new_one() {
    let queue = Queue::<u32>::default();
    let receiver = queue.send_or_start(1).expect("no worker yet");

    assert_eq!(queue.next(&receiver, Duration::ZERO), Some(1));
    assert_eq!(queue.next(&receiver, Duration::ZERO), None);
    assert!(queue.send_or_start(2).is_some());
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
