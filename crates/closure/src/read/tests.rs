use drakeflake_exec::testing::{ScriptedRunner, failure, success};

use super::*;

/// Two paths that exist, standing in for the store.
struct Store {
    dir: tempfile::TempDir,
    root: PathBuf,
}

impl Store {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("a-nixos-system-alpha");
        std::fs::write(&root, "").unwrap();
        std::fs::write(dir.path().join("b-hello-2.12"), "").unwrap();

        Self { dir, root }
    }

    fn answer(&self) -> String {
        let hello = self.dir.path().join("b-hello-2.12");

        serde_json::json!({
            self.root.to_str().unwrap(): { "narSize": 1, "references": [hello] },
            hello.to_str().unwrap(): { "narSize": 2, "references": [] },
        })
        .to_string()
    }

    fn file(&self) -> PathBuf {
        self.dir.path().join("closure.json")
    }
}

#[test]
fn a_kept_closure_is_read_without_nix() {
    let store = Store::new();
    let roots = [store.root.clone()];
    let (runner, exec) = ScriptedRunner::answering(vec![Ok(success(&store.answer()))]);

    let first = read(&exec, &roots, Some(&store.file())).unwrap();
    let second = read(&exec, &roots, Some(&store.file())).unwrap();

    assert_eq!(runner.calls().len(), 1);
    assert_eq!(first.packages().count(), 2);
    assert_eq!(second.packages().count(), 2);
}

#[test]
fn another_system_or_a_collected_path_asks_nix_again() {
    let store = Store::new();
    let roots = [store.root.clone()];
    let (runner, exec) = ScriptedRunner::start({
        let answer = store.answer();
        move |_| Ok(success(&answer))
    });

    read(&exec, &roots, Some(&store.file())).unwrap();
    read(&exec, &["/nix/store/other".into()], Some(&store.file())).unwrap();
    assert_eq!(runner.calls().len(), 2);

    read(&exec, &roots, Some(&store.file())).unwrap();
    assert_eq!(runner.calls().len(), 3);

    std::fs::remove_file(store.dir.path().join("b-hello-2.12")).unwrap();
    read(&exec, &roots, Some(&store.file())).unwrap();
    assert_eq!(runner.calls().len(), 4);
}

#[test]
fn what_was_built_here_survives_the_cache_and_an_older_cache_is_ignored() {
    let store = Store::new();
    let hello = store.dir.path().join("b-hello-2.12");

    let answer = serde_json::json!({
        hello.to_str().unwrap(): { "narSize": 2_u64, "references": [], "ultimate": true, "deriver": "/nix/store/x-hello.drv", "ca": null },
    })
    .to_string();

    let roots = [hello];

    let old = serde_json::json!({
        "roots": roots,
        "infos": { roots[0].to_str().unwrap(): { "narSize": 2_u64, "references": [] } },
    });

    std::fs::write(store.file(), old.to_string()).unwrap();
    let (runner, exec) = ScriptedRunner::answering(vec![Ok(success(&answer))]);

    for _ in ["Nix", "cache"] {
        let closure = read(&exec, &roots, Some(&store.file())).unwrap();
        let built = closure.packages().next().unwrap().built_by.as_deref();
        assert_eq!(built, Some("/nix/store/x-hello.drv"));
    }

    assert_eq!(runner.calls().len(), 1);
}

#[test]
fn a_failed_answer_is_not_kept() {
    let store = Store::new();
    let (_runner, exec) = ScriptedRunner::answering(vec![Ok(failure("error: no such path"))]);

    read(
        &exec,
        core::slice::from_ref(&store.root),
        Some(&store.file()),
    )
    .unwrap_err();

    assert!(!store.file().exists());
}
