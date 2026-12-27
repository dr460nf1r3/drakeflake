use drakeflake_impact::Impact;

use super::*;

fn change() -> LockChange {
    LockChange::of("old".to_owned(), "new".to_owned())
}

fn after(messages: Vec<GuidedMsg>) -> Guided {
    let mut guided = Guided::default();

    for message in messages {
        guided.handle(message);
    }

    guided
}

#[test]
fn a_failed_build_can_put_the_lock_back() {
    let mut guided = after(vec![
        GuidedMsg::At(Step::Update),
        GuidedMsg::Locked(change()),
        GuidedMsg::At(Step::Build),
        GuidedMsg::Stopped(Outcome::Failed),
    ]);

    let json = guided.json();
    assert_eq!(json["state"], "failed");
    assert_eq!(json["step"], "build");
    assert_eq!(json["can_put_back"], true);

    guided.handle(GuidedMsg::PutBack(Outcome::Failed));
    assert_eq!(guided.json()["state"], "failed");
    assert_eq!(guided.json()["undo_failed"], true);
    assert_eq!(guided.json()["can_put_back"], true);

    guided.handle(GuidedMsg::PutBack(Outcome::Succeeded));
    assert_eq!(guided.json()["state"], "put-back");
    assert_eq!(guided.json()["undo_failed"], false);
    assert_eq!(guided.json()["can_put_back"], false);
}

#[test]
fn nothing_can_be_put_back_when_the_lock_stayed() {
    let guided = after(vec![
        GuidedMsg::At(Step::Update),
        GuidedMsg::Stopped(Outcome::Cancelled),
    ]);

    assert_eq!(guided.json()["state"], "cancelled");
    assert_eq!(guided.json()["can_put_back"], false);
}

#[test]
fn the_comparison_waits_for_the_user() {
    let guided = after(vec![
        GuidedMsg::At(Step::Update),
        GuidedMsg::At(Step::Compare),
        GuidedMsg::Ready(Compared::Impact(Box::default())),
    ]);

    let json = guided.json();
    assert_eq!(json["state"], "ready");
    assert_eq!(json["impact"]["same"], false);
    assert_eq!(json["note"], "");
}

#[test]
fn a_system_of_another_machine_is_not_compared() {
    let guided = after(vec![
        GuidedMsg::At(Step::Update),
        GuidedMsg::Ready(Compared::OtherHost),
    ]);

    let json = guided.json();
    assert_eq!(json["state"], "ready");
    assert_eq!(json["impact"], Value::Null);
    assert_ne!(json["note"], "");
}

#[test]
fn an_applied_update_says_why_it_is_not_committed() {
    let cases = [
        (CommitResult::Committed, "committed"),
        (CommitResult::Unchanged, "unchanged"),
        (CommitResult::Off, "off"),
        (CommitResult::NoRepository, "no-repository"),
        (CommitResult::Failed, "failed"),
    ];

    for (result, expected) in cases {
        let applied = after(vec![GuidedMsg::At(Step::Apply), GuidedMsg::Applied(result)]);
        assert_eq!(applied.json()["commit"], expected);
    }
}

#[test]
fn a_run_for_the_host_before_is_never_ready_to_apply() {
    let mut guided = after(vec![GuidedMsg::At(Step::Update)]);
    guided.start_over();

    guided.handle(GuidedMsg::Locked(change()));
    guided.handle(GuidedMsg::At(Step::Build));
    guided.handle(GuidedMsg::Ready(Compared::OtherHost));

    assert_eq!(guided.json()["state"], "idle");
    assert_eq!(guided.json()["can_put_back"], true);
}

#[test]
fn a_second_update_goes_back_to_the_first_lock() {
    let mut guided = after(vec![GuidedMsg::Locked(change())]);
    guided.start_over();
    guided.handle(GuidedMsg::Locked(LockChange::of(
        "new".to_owned(),
        "newest".to_owned(),
    )));

    let undo = LockChange::of("old".to_owned(), "newest".to_owned());
    assert_eq!(guided.lock_change(), Some(undo));
}

#[test]
fn a_lock_edited_in_between_is_where_the_undo_ends() {
    let edited = LockChange::of("edited".to_owned(), "newest".to_owned());
    let guided = after(vec![
        GuidedMsg::Locked(change()),
        GuidedMsg::Locked(edited.clone()),
    ]);

    assert_eq!(guided.lock_change(), Some(edited));
}

#[test]
fn the_end_says_whether_the_new_kernel_waits_for_a_restart() {
    for (findings, reboot) in [(vec![Finding::Reboot], true), (Vec::new(), false)] {
        let guided = after(vec![
            GuidedMsg::At(Step::Update),
            GuidedMsg::Ready(Compared::Impact(Box::new(Impact {
                findings,
                ..Impact::default()
            }))),
            GuidedMsg::At(Step::Apply),
            GuidedMsg::Applied(CommitResult::Committed),
        ]);

        assert_eq!(guided.json()["reboot"], reboot);
    }
}

#[test]
fn a_second_try_forgets_why_the_first_one_stopped() {
    let mut guided = after(vec![
        GuidedMsg::At(Step::Apply),
        GuidedMsg::Why(Stop::NoRights),
        GuidedMsg::Stopped(Outcome::Cancelled),
    ]);

    guided.handle(GuidedMsg::Why(Stop::Declined));
    assert_eq!(guided.json()["stop"], "no-rights", "of another run");

    guided.handle(GuidedMsg::At(Step::Apply));
    assert_eq!(guided.json()["stop"], "");
}
