use core::time::Duration;
use std::sync::mpsc::{Receiver, channel};

use drakeflake_exec::ExecError;

use super::*;
use crate::hub::SearchMsg;
use crate::hub::test_support::{console_lines, hub_with, local_target};

const WAIT: Duration = Duration::from_secs(10);

type Answer = Reply<&'static str, HubError>;

fn hub() -> Arc<Hub> {
    hub_with(Some(local_target("/flake".as_ref())))
}

fn load(hub: &Hub, is_same: bool) {
    hub.session().begin_load(None, |_| is_same);
}

fn refused() -> HubError {
    HubError::invalid("no")
}

/// A question about the target that works until the sender is used or gone.
fn held(
    hub: &Arc<Hub>,
    end: Result<&'static str, HubError>,
) -> (Ticket, impl FnOnce(), Receiver<Answer>) {
    let (go_on, wait) = channel::<()>();
    let (tell, told) = channel();

    let ticket = hub.ask_about_target(
        "test",
        move |_, _| {
            _ = wait.recv();
            end
        },
        move |_, reply| tell.send(reply).unwrap(),
    );

    (ticket, move || drop(go_on), told)
}

#[test]
fn an_answer_ends_the_question() {
    let hub = hub();
    let mut request = Request::default();

    for (end, answer, error) in [(Ok("yes"), Some("yes"), ""), (Err(refused()), None, "no")] {
        let (ticket, go_on, told) = held(&hub, end);
        request.ask((), ticket);
        assert!(request.is_running());

        go_on();
        assert_eq!(request.answer(told.recv_timeout(WAIT).unwrap()), answer);
        assert!(!request.is_running());
        assert_eq!(request.error(), error);
    }
}

#[test]
fn a_cancel_waits_for_the_end_and_is_no_error() {
    let hub = hub();
    let mut request = Request::default();
    let (ticket, go_on, told) = held(&hub, Err(refused()));
    request.ask((), ticket);

    request.cancel();
    assert!(request.is_running());

    go_on();
    assert_eq!(request.answer(told.recv_timeout(WAIT).unwrap()), None);
    assert!(!request.is_running());
    assert_eq!(request.error(), "");
}

#[test]
fn a_reload_stops_a_question_about_the_target_and_says_so() {
    let hub = hub();
    let mut request = Request::default();
    let (ticket, go_on, told) = held(&hub, Err(refused()));
    request.ask((), ticket);

    load(&hub, true);
    go_on();

    assert_eq!(request.answer(told.recv_timeout(WAIT).unwrap()), None);
    assert!(!request.is_running());
    assert!(request.error().contains("read again"));
}

#[test]
fn an_answer_that_is_ready_despite_a_reload_counts() {
    let hub = hub();
    let mut request = Request::default();
    let (ticket, go_on, told) = held(&hub, Ok("yes"));
    request.ask((), ticket);

    load(&hub, true);
    go_on();

    assert_eq!(
        request.answer(told.recv_timeout(WAIT).unwrap()),
        Some("yes")
    );
}

#[test]
fn nothing_is_heard_about_a_target_that_was_left() {
    let hub = hub();
    let (_ticket, go_on, told) = held(&hub, Ok("yes"));

    load(&hub, false);
    go_on();

    told.recv_timeout(WAIT).unwrap_err();
}

#[test]
fn a_panic_ends_the_question_too() {
    let hub = hub();
    let mut request = Request::default();

    let ticket = hub.ask(
        "test",
        |_| -> Result<_, ExecError> { panic!("on purpose") },
        |mail, reply| mail.search.post(SearchMsg::Flake(reply)),
    );

    request.ask((), ticket);

    let Some(SearchMsg::Flake(reply)) = hub.mail.search.wait_take(WAIT).pop() else {
        panic!("the question has an end");
    };

    assert_eq!(request.answer(reply), None);
    assert!(request.error().contains("without an answer"));

    let deadline = std::time::Instant::now() + WAIT;
    while !console_lines(&hub).iter().any(|line| line.contains("test")) {
        assert!(std::time::Instant::now() < deadline, "the Console says why");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_question_without_a_target_is_answered() {
    let hub = hub_with(None);
    let mut request = Request::default();
    let (ticket, _go_on, told) = held(&hub, Ok("yes"));
    request.ask((), ticket);

    assert_eq!(request.answer(told.recv_timeout(WAIT).unwrap()), None);
    assert_eq!(request.error(), HubError::NoTarget.to_string());
}

#[test]
fn a_question_about_no_target_goes_on_over_every_load() {
    let hub = hub();
    let (go_on, wait) = channel::<()>();
    let (tell, told) = channel();

    let _ticket = hub.ask(
        "test",
        move |job| {
            wait.recv_timeout(WAIT).unwrap();
            Ok::<_, HubError>(job.token.is_cancelled())
        },
        move |_, reply| tell.send(reply).unwrap(),
    );

    load(&hub, false);
    go_on.send(()).unwrap();

    let reply = told.recv_timeout(WAIT).unwrap();
    assert_eq!(reply.into_result().ok(), Some(false));
}

#[test]
fn a_newer_question_cancels_the_older_one_and_drops_its_answer() {
    let mut request = Request::default();
    let older = request.pretend::<_, HubError>('a', Ok(1_i32));
    let token = CancelToken::new();
    request.ask(
        'a',
        Ticket {
            token: token.clone(),
            ..Ticket::default()
        },
    );

    let newer = request.pretend::<_, HubError>('b', Ok(2_i32));

    assert!(token.is_cancelled());
    assert_eq!(request.answer(older), None);
    assert_eq!(request.job(), Some('b'));
    assert_eq!(request.answer(newer), Some(2_i32));
}

#[test]
fn what_a_job_tells_stops_with_its_target() {
    let hub = hub();
    let (go_on, wait) = channel::<()>();
    let (tell, told) = channel();

    hub.tell_about_target("test", move |job, _| {
        job.post(|_| tell.send("first").unwrap());
        wait.recv_timeout(WAIT).unwrap();
        job.post(|_| tell.send("second").unwrap());
    });

    assert_eq!(told.recv_timeout(WAIT), Ok("first"));
    load(&hub, false);
    go_on.send(()).unwrap();
    told.recv_timeout(WAIT).unwrap_err();
}

#[test]
fn a_reload_does_not_stop_what_a_job_tells() {
    let hub = hub();
    let (go_on, wait) = channel::<()>();
    let (tell, told) = channel();

    hub.tell_about_target("test", move |job, _| {
        wait.recv_timeout(WAIT).unwrap();
        job.post(|_| tell.send(job.token.is_cancelled()).unwrap());
    });

    load(&hub, true);
    go_on.send(()).unwrap();
    assert_eq!(told.recv_timeout(WAIT), Ok(false));
}
