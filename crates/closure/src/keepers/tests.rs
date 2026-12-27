use std::os::unix::fs::symlink;

use drakeflake_exec::testing::{ScriptedRunner, failure, success};

use super::*;
use crate::generations::DAY;

const NOW: u64 = 100 * DAY;

fn link(path: &str, target: &str, days_old: u64) -> Link {
    Link {
        path: path.into(),
        target: format!("/nix/store/{target}"),
        modified: Some(NOW - days_old * DAY),
    }
}

/// Every path takes the space its number says, and nothing refers to anything.
fn keepers(groups: Vec<(Holder, Vec<Link>)>) -> Keepers {
    let infos: BTreeMap<String, serde_json::Value> = groups
        .iter()
        .flat_map(|(_, links)| links)
        .map(|link| link.target.clone())
        .chain(["/nix/store/1-unused".to_owned()])
        .map(|path| {
            let size: u64 = path
                .trim_start_matches("/nix/store/")
                .split('-')
                .next()
                .unwrap()
                .parse()
                .unwrap();

            (
                path,
                serde_json::json!({ "narSize": size, "references": [] }),
            )
        })
        .collect();

    let settings = crate::store::Settings {
        outputs: false,
        derivations: false,
    };

    let store = Store::parse(&serde_json::to_string(&infos).unwrap(), settings).unwrap();

    Keepers::new(Arc::new(store), groups.into_iter().collect())
}

fn machine() -> Keepers {
    let profile = |name: &str| Holder::Profile(format!("/profiles/{name}").into());

    keepers(vec![
        (
            profile("system"),
            vec![
                link("/profiles/system-1-link", "10-first", 50),
                link("/profiles/system-2-link", "20-booted", 40),
                link("/profiles/system-3-link", "30-new", 0),
            ],
        ),
        (
            profile("other"),
            vec![
                link("/profiles/other-1-link", "100-other", 50),
                link("/profiles/other-2-link", "200-other", 0),
            ],
        ),
        (
            Holder::DevShell("/work/old".into()),
            vec![link("/work/old/.direnv/a", "1000-shell", 30)],
        ),
        (
            Holder::DevShell("/work/new".into()),
            vec![link("/work/new/.direnv/a", "2000-shell", 1)],
        ),
        (
            Holder::Result("/work/result".into()),
            vec![link("/work/result", "4000-result", 30)],
        ),
        (
            Holder::Other("/work/config".into()),
            vec![link("/work/config", "8000-config", 90)],
        ),
        (
            Holder::Running,
            vec![link("/run/booted-system", "20-booted", 0)],
        ),
    ])
}

fn nh(spared: &[&str]) -> Reach {
    Reach::Nh {
        spared: spared.iter().map(|target| (*target).to_owned()).collect(),
    }
}

fn cleanup(reach: Reach, shells: DevShells) -> Cleanup {
    Cleanup {
        reach,
        shells,
        retention: Retention { keep: 1, days: 7 },
        now: NOW,
    }
}

fn paths(preview: &Preview<'_>) -> Vec<String> {
    let mut paths: Vec<_> = preview
        .parts
        .iter()
        .flat_map(|(_, links)| links)
        .map(|link| link.path.display().to_string())
        .collect();

    paths.sort();

    paths
}

#[test]
fn a_cleanup_with_nh_takes_old_generations_shells_and_results() {
    let machine = machine();
    let preview = machine.preview(&cleanup(nh(&[]), DevShells::Clean));

    assert_eq!(
        paths(&preview),
        [
            "/profiles/other-1-link",
            "/profiles/system-1-link",
            "/profiles/system-2-link",
            "/work/old/.direnv/a",
            "/work/result",
        ]
    );
    assert_eq!(
        preview.freed,
        1 + 10 + 100 + 1000 + 4000,
        "the booted system stays in use without its generation"
    );
}

#[test]
fn a_cleanup_with_nh_keeps_the_generations_up_to_the_booted_one() {
    let machine = machine();
    let preview = machine.preview(&cleanup(nh(&["/nix/store/20-booted"]), DevShells::Clean));

    assert_eq!(preview.keep, 2);
    assert!(!paths(&preview).contains(&"/profiles/system-2-link".to_owned()));
    assert!(paths(&preview).contains(&"/profiles/system-1-link".to_owned()));
}

#[test]
fn kept_dev_shells_stay_and_results_go() {
    let machine = machine();
    let preview = machine.preview(&cleanup(nh(&[]), DevShells::Keep));

    assert!(!paths(&preview).contains(&"/work/old/.direnv/a".to_owned()));
    assert_eq!(preview.freed, 4111);
}

#[test]
fn a_cleanup_without_nh_takes_only_its_profiles_and_spares_the_booted_system() {
    let machine = machine();
    let reach = Reach::Profiles {
        profiles: vec!["/profiles/system".into()],
        spared: vec!["/nix/store/20-booted".to_owned()],
    };

    let preview = machine.preview(&cleanup(reach, DevShells::Clean));

    assert_eq!(paths(&preview), ["/profiles/system-1-link"]);
    assert_eq!(preview.freed, 11);
}

#[test]
fn a_kept_path_is_not_announced_as_going() {
    let machine = keepers(vec![
        (
            Holder::Result("/work/result".into()),
            vec![link("/work/result", "40-result", 30)],
        ),
        (
            Holder::Pin("/pins/40".into()),
            vec![link("/pins/40", "40-result", 30)],
        ),
    ]);

    let preview = machine.preview(&cleanup(nh(&[]), DevShells::Clean));

    assert_eq!(paths(&preview), Vec::<String>::new());
    assert_eq!(preview.freed, 1);
}

#[test]
#[ignore = "reads the store of this machine"]
fn the_unused_size_matches_what_nix_would_delete() {
    let exec = Context::system();
    let places = Places {
        tried: Some("/nonexistent/try".into()),
        pins: "/nonexistent/pins".into(),
    };

    let keepers = Keepers::read(&exec, &places, None).unwrap();

    let dead = exec
        .run(Invocation::new(
            "nix-store",
            ["--gc", "--print-dead"],
            Duration::from_mins(5),
        ))
        .unwrap();

    let dead: HashSet<&str> = dead.stdout().lines().collect();

    let expected = keepers.store.size_of(&dead);

    let gap = expected.abs_diff(keepers.unused());
    assert!(
        gap <= expected / 50 + 50_000_000,
        "Nix frees {expected}, calculated {}",
        keepers.unused()
    );
}

#[test]
fn the_largest_keeper_comes_first_and_unused_paths_are_counted() {
    let machine = machine();

    assert_eq!(machine.list()[0].alone, 8000);
    assert_eq!(machine.unused(), 1);
}

#[test]
fn a_known_store_is_read_again_only_for_a_new_path() {
    let dir = tempfile::tempdir().unwrap();
    symlink("/nix/store/5-a", dir.path().join("result")).unwrap();
    let places = Places {
        tried: Some(dir.path().join("try")),
        pins: dir.path().join("pins"),
    };

    let result = dir.path().join("result").display().to_string();

    let (runner, exec) = ScriptedRunner::start(move |call| {
        Ok(success(&if call.program == "nix-store" {
            format!(
                "\"{result}\" -> /nix/store/5-a\n/proc/1/exe -> /nix/store/6-b\n/proc/2/exe -> /nix/store/6-b\n"
            )
        } else if call.has_arg("path-info") {
            r#"{"/nix/store/5-a":{"narSize":5,"references":[]},"/nix/store/6-b":{"narSize":6,"references":[]}}"#.to_owned()
        } else {
            String::new()
        }))
    });

    let first = Keepers::read(&exec, &places, None).unwrap();
    assert_eq!(first.list().len(), 2);
    assert_eq!(first.list()[0].links.len(), 1, "a path in use twice is one");
    assert_eq!(
        first.list()[1].holder,
        Holder::Result(dir.path().join("result"))
    );
    let calls = runner.calls().len();

    Keepers::read(&exec, &places, Some(first.store())).unwrap();
    assert_eq!(runner.calls().len(), calls + 1);

    Keepers::read(&exec, &places, Some(Arc::new(Store::default()))).unwrap();
    assert_eq!(runner.calls().len(), calls * 2 + 1);
}

#[test]
fn an_answer_nix_refuses_is_an_error() {
    let places = Places {
        tried: Some("/try".into()),
        pins: "/pins".into(),
    };

    let (_runner, exec) =
        ScriptedRunner::answering(vec![Ok(failure("error: cannot connect to the daemon"))]);

    let error = Keepers::read(&exec, &places, None).unwrap_err();
    assert_eq!(error.to_string(), "error: cannot connect to the daemon");
}
