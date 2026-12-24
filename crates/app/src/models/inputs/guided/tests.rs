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
    assert_eq!(guided.json()["can_put_back"], true);

    guided.handle(GuidedMsg::PutBack(Outcome::Succeeded));
    assert_eq!(guided.json()["state"], "put-back");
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
        GuidedMsg::At(Step::Compare),
        GuidedMsg::Ready(Some(Review::Changes {
            lines: vec!["git: 1 → 2".to_owned()],
            cut: Cut::AtLimit,
        })),
    ]);

    let json = guided.json();
    assert_eq!(json["state"], "ready");
    assert_eq!(json["changes"][0], "git: 1 → 2");
    assert_eq!(json["cut"], true);
}

#[test]
fn an_applied_update_says_whether_it_is_committed() {
    let committed = after(vec![GuidedMsg::Applied(FileInGit::Committed)]);
    let kept = after(vec![GuidedMsg::Applied(FileInGit::Known)]);

    assert_eq!(committed.json()["committed"], true);
    assert_eq!(kept.json()["committed"], false);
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
