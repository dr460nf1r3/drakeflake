use drakeflake_closure::Places;
use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;
use crate::hub::Unanswered;

/// A cleanup only takes links that are old on disk, so this makes one in `folder`.
pub fn cleaned(folder: &Path) -> Value {
    let shell = folder.join(".direnv/profile");
    std::fs::create_dir_all(folder.join(".direnv")).unwrap();
    std::os::unix::fs::symlink("/nix/store/a-site-env", &shell).unwrap();

    let aged = std::process::Command::new("touch")
        .args(["-h", "-t", "202001010000"])
        .arg(&shell)
        .status()
        .unwrap();

    assert!(aged.success());

    read(&format!("{} -> /nix/store/a-site-env\n", shell.display())).preview(1, 0, DevShells::Clean)
}

/// A shell, a build result whose path is kept, and a kept path without another link.
pub fn kept() -> Kept {
    read(
        "/work/site/.direnv/profile -> /nix/store/a-site-env\n\
                 /work/site/.direnv/inputs/x -> /nix/store/x-source.drv\n\
                 /work/result -> /nix/store/b-hello-2.12\n\
                 /state/pins/b -> /nix/store/b-hello-2.12\n\
                 /state/pins/c -> /nix/store/c-old-1.0\n\
                 /work/.config.yaml -> /nix/store/d-config\n",
    )
}

fn read(roots: &str) -> Kept {
    let roots = roots.to_owned();

    let (_runner, exec) = ScriptedRunner::start(move |call| {
        Ok(success(if call.program == "nix-store" {
            &roots
        } else if call.has_arg("path-info") {
            r#"{
                "/nix/store/a-site-env": { "narSize": 500, "references": [] },
                "/nix/store/x-source.drv": { "narSize": 1, "references": [] },
                "/nix/store/b-hello-2.12": { "narSize": 40, "references": [] },
                "/nix/store/c-old-1.0": { "narSize": 30, "references": [] },
                "/nix/store/d-config": { "narSize": 2, "references": [] },
                "/nix/store/e-unused": { "narSize": 7, "references": [] }
            }"#
        } else {
            ""
        }))
    });

    let places = Places {
        tried: Some("/cache/try".into()),
        pins: "/state/pins".into(),
    };

    let mut kept = Kept::default();
    let found = Keepers::read(&exec, &places, None)
        .map(|keepers| (keepers, Reach::Nh { spared: Vec::new() }));

    arrive(&mut kept, found);
    kept
}

fn arrive(kept: &mut Kept, found: Result<(Keepers, Reach), ClosureError>) {
    let reply = kept.request.pretend((), found.map_err(Unanswered::Failed));
    kept.arrived(reply);
}

fn row<'a>(kept: &'a Kept, id: &str) -> &'a Value {
    kept.value["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == id)
        .unwrap_or_else(|| panic!("no row {id} in {}", kept.value))
}

#[test]
fn a_kept_path_is_marked_on_its_own_row_and_listed_once() {
    let kept = kept();

    assert_eq!(kept.value["rows"].as_array().unwrap().len(), 4);
    assert_eq!(row(&kept, "result:/work/result")["kept"], true);
    assert_eq!(row(&kept, "pin:/state/pins/c")["name"], "old");
    assert_eq!(row(&kept, "shell:/work/site")["kept"], false);
    assert_eq!(row(&kept, "shell:/work/site")["freed"], 501_u64);
    assert_eq!(kept.value["unused"], 7_u64);
}

#[test]
fn the_actions_of_a_row_change_only_its_own_links() {
    let kept = kept();
    let change = |id: &str, action: &str| kept.change(id, action).map(|(change, _)| change);

    assert_eq!(
        change("shell:/work/site", "keep"),
        Some(LinkChange::Pin(vec!["/nix/store/a-site-env".to_owned()])),
        "a derivation is not kept, Nix would build it"
    );
    assert_eq!(
        change("result:/work/result", "release"),
        Some(LinkChange::Remove(vec!["/state/pins/b".into()]))
    );
    assert_eq!(
        change("result:/work/result", "remove"),
        Some(LinkChange::Remove(vec!["/work/result".into()]))
    );
    assert_eq!(change("other:/work/.config.yaml", "remove"), None);
    assert_eq!(change("result:/gone", "remove"), None);
}

#[test]
fn a_preview_without_links_on_disk_frees_only_what_is_unused() {
    let kept = kept();
    let preview = kept.preview(1, 0, DevShells::Clean);

    assert_eq!(preview["freed"], 7_u64, "a link without a date stays");
    assert_eq!(preview["parts"], json!([]));
    assert_eq!(kept.preview(-1, 0, DevShells::Clean), Value::Null);
}

#[test]
fn a_failed_read_shows_its_error_and_no_rows() {
    let mut kept = kept();
    arrive(
        &mut kept,
        Err(ClosureError::Nix("error: no daemon".to_owned())),
    );

    assert!(!kept.is_loading());
    assert_eq!(kept.value["error"], "error: no daemon");
    assert!(kept.store().is_none());
    assert_eq!(kept.preview(1, 0, DevShells::Clean), Value::Null);
}
