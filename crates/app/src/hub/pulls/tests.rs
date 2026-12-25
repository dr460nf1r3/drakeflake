use core::time::Duration;
use std::path::Path;

use drakeflake_exec::testing::{Call, ScriptedRunner, success};
use drakeflake_exec::{Captured, ExecError};
use drakeflake_pulls::GithubError;

use super::*;
use crate::hub::fleet::Reload;
use crate::hub::test_support::{local_target, reloading_hub};
use crate::hub::{Request, Unanswered};

const WAIT: Duration = Duration::from_secs(10);
const LOCK: &str = r#"{
  "nodes": {
    "nixpkgs": {
      "locked": {"type": "github", "owner": "NixOS", "repo": "nixpkgs", "rev": "2222222222222222222222222222222222222222"},
      "original": {"type": "github", "owner": "NixOS", "repo": "nixpkgs", "ref": "nixos-unstable"}
    },
    "root": {"inputs": {"nixpkgs": "nixpkgs"}}
  },
  "root": "root",
  "version": 7
}"#;

type Reply = Result<Captured, ExecError>;

fn open_pull() -> Captured {
    success(
        "{\"title\":\"firefox: update\",\"state\":\"open\",\"base\":{\"ref\":\"master\",\"repo\":{\"default_branch\":\"master\"}}}\n200 9 1",
    )
}

fn hub(
    dir: &Path,
    github: impl Fn(&Call) -> Reply + Send + Sync + 'static,
) -> (Arc<ScriptedRunner>, Arc<Hub>) {
    std::fs::write(dir.join("flake.nix"), "{ }").unwrap();
    std::fs::write(dir.join("flake.lock"), LOCK).unwrap();

    let (runner, context) = ScriptedRunner::start(github);
    let hub = Arc::new(Hub::with_context(context));
    hub.session()
        .update(|state| state.target = Some(local_target(dir)));

    (runner, hub)
}

/// The messages up to the one that ends the job.
fn answers(hub: &Hub, ends: impl Fn(&PullsMsg) -> bool) -> Vec<PullsMsg> {
    let mut seen = Vec::new();

    while !seen.iter().any(&ends) {
        let arrived = hub.mail.pulls.wait_take(WAIT);
        assert!(!arrived.is_empty(), "the job never answered");
        seen.extend(arrived);
    }

    seen
}

fn added(hub: &Arc<Hub>, text: &str, input: &str) -> Vec<PullsMsg> {
    _ = add(
        hub,
        text.parse().unwrap(),
        input.to_owned(),
        LoginUse::Anonymous,
    );
    answers(hub, |message| matches!(message, PullsMsg::Added(_)))
}

fn shown(messages: &[PullsMsg]) -> Option<&[Tracked]> {
    messages.iter().find_map(|message| match message {
        PullsMsg::Shown {
            sources: _,
            pulls,
            set_aside: _,
        } => Some(pulls.as_slice()),
        PullsMsg::Unavailable(_)
        | PullsMsg::Checked(_)
        | PullsMsg::Added(_)
        | PullsMsg::Suggested(_, _)
        | PullsMsg::EditFailed(_) => None,
    })
}

#[test]
fn an_added_pull_request_is_kept_until_it_is_removed() {
    let dir = tempfile::tempdir().unwrap();
    let (_, hub) = hub(dir.path(), |_| Ok(open_pull()));

    let messages = added(&hub, "605218", "");
    assert_eq!(shown(&messages).unwrap()[0].title, "firefox: update");

    load(&hub);
    let loaded = answers(&hub, |message| {
        shown(core::slice::from_ref(message)).is_some()
    });

    assert_eq!(shown(&loaded).unwrap().len(), 1);

    remove(&hub, Repo::nixpkgs(), 605_218);
    let removed = answers(&hub, |message| {
        shown(core::slice::from_ref(message)).is_some()
    });

    assert_eq!(shown(&removed).unwrap(), []);
}

#[test]
fn the_last_list_of_many_removals_is_empty() {
    const COUNT: u32 = 40;

    let dir = tempfile::tempdir().unwrap();
    let (_, hub) = hub(dir.path(), |_| Ok(open_pull()));

    store(hub.caches())
        .unwrap()
        .update(&dir.path().to_string_lossy(), |pulls| {
            pulls.extend(
                (1..=COUNT)
                    .map(|number| Tracked::new("nixpkgs".to_owned(), Repo::nixpkgs(), number)),
            );
        })
        .unwrap();

    for number in 1..=COUNT {
        remove(&hub, Repo::nixpkgs(), number);
    }

    let mut seen = Vec::new();

    while seen.len() < usize::try_from(COUNT).unwrap() {
        let arrived = hub.mail.pulls.wait_take(WAIT);
        assert!(!arrived.is_empty(), "a removal never answered");
        seen.extend(arrived);
    }

    assert_eq!(shown(&seen[seen.len() - 1..]).unwrap(), []);
}

#[test]
fn a_refused_pull_request_leaves_no_entry() {
    let dir = tempfile::tempdir().unwrap();
    let (runner, hub) = hub(dir.path(), |_| Ok(success("{}\n404 9 1")));

    let refused = |text: &str, input: &str| {
        let mut messages = added(&hub, text, input);
        assert!(shown(&messages).is_none());

        match messages.pop() {
            Some(PullsMsg::Added(reply)) => match reply.into_result() {
                Err(Unanswered::Failed(error)) => error,
                other => panic!("not refused: {other:?}"),
            },
            other => panic!("not answered: {other:?}"),
        }
    };

    assert!(matches!(refused("a/b#5", ""), PullsError::NotAnInput(_)));
    assert!(matches!(refused("5", "gone"), PullsError::NotAnInput(_)));
    assert!(runner.calls().iter().all(|call| call.program != "curl"));
    assert!(matches!(
        refused("5", "nixpkgs"),
        PullsError::Github(GithubError::NotFound)
    ));
}

#[test]
fn a_pull_request_cancelled_while_it_is_added_is_not_kept() {
    let dir = tempfile::tempdir().unwrap();
    let (asked, requests) = std::sync::mpsc::channel();

    // GitHub answers although the request was cancelled meanwhile.
    let (_, hub) = hub(dir.path(), move |call| {
        asked.send(()).unwrap();

        while !call.is_cancelled() {
            std::thread::sleep(Duration::from_millis(1));
        }

        Ok(open_pull())
    });

    let mut request = Request::default();
    let reference = "605218".parse().unwrap();
    request.ask((), add(&hub, reference, String::new(), LoginUse::Anonymous));

    requests.recv_timeout(WAIT).unwrap();
    request.cancel();

    let mut messages = answers(&hub, |message| matches!(message, PullsMsg::Added(_)));

    let Some(PullsMsg::Added(reply)) = messages.pop() else {
        panic!("the question has an end");
    };

    assert!(messages.is_empty() && request.answer(reply).is_none());
    assert_eq!(
        (request.is_running(), request.error()),
        (false, String::new())
    );

    let kept = store(hub.caches())
        .unwrap()
        .load(&dir.path().to_string_lossy());

    assert_eq!(kept.unwrap().pulls, []);
}

#[test]
fn the_same_pull_request_is_added_once() {
    let dir = tempfile::tempdir().unwrap();
    let (_, hub) = hub(dir.path(), |_| Ok(open_pull()));
    added(&hub, "605218", "");

    let mut again = added(&hub, "https://github.com/nixos/nixpkgs/pull/605218", "");

    let Some(PullsMsg::Added(reply)) = again.pop() else {
        panic!("the question has an end");
    };

    assert!(again.is_empty());
    assert!(matches!(
        reply.into_result(),
        Err(Unanswered::Failed(PullsError::AlreadyTracked))
    ));
}

#[test]
fn without_a_lock_file_the_page_is_told_why() {
    let dir = tempfile::tempdir().unwrap();
    let (_, hub) = hub(dir.path(), |_| Ok(open_pull()));
    std::fs::write(dir.path().join("flake.lock"), "broken").unwrap();

    load(&hub);

    assert!(matches!(
        hub.mail.pulls.wait_take(WAIT).as_slice(),
        [PullsMsg::Unavailable(PullsError::Lock(_))]
    ));
}

#[test]
fn the_list_of_a_flake_that_was_left_is_not_shown() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("flake.lock"), LOCK).unwrap();

    for (reload, is_shown) in [(Reload::SameFlake, true), (Reload::OtherFlake, false)] {
        let hub = reloading_hub(local_target(dir.path()), reload, |_| Ok(open_pull()));
        let messages = added(&hub, "605218", "");

        assert_eq!(shown(&messages).is_some(), is_shown, "{reload:?}");
    }
}
