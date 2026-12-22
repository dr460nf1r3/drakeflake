use std::os::unix::fs::PermissionsExt as _;
use std::process::Command;

use super::*;

const ENCRYPTED: &str = r#"{ "wifi": "ENC[AES256_GCM,data:x]", "sops": { "lastmodified": "2026-01-01T00:00:00Z", "age": [ { "recipient": "age1x" } ] } }"#;

fn git(dir: &Path, args: &[&str]) {
    let done = Command::new("git").arg("-C").arg(dir).args(args).status();
    assert!(done.unwrap().success());
}

#[test]
fn encrypted_files_are_found_and_new_ones_marked() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path();
    std::fs::create_dir_all(path.join("secrets")).unwrap();
    std::fs::write(path.join("secrets/a.json"), ENCRYPTED).unwrap();
    std::fs::write(path.join("secrets/plain.json"), "{ \"wifi\": \"x\" }").unwrap();
    git(path, &["init", "-q"]);
    git(path, &["add", "."]);
    std::fs::write(path.join("secrets/b.json"), ENCRYPTED).unwrap();

    let found: Vec<_> = secret_files(&Context::system(), path)
        .into_iter()
        .map(|file| (file.name, file.untracked))
        .collect();

    assert_eq!(
        found,
        [
            ("secrets/a.json".to_owned(), false),
            ("secrets/b.json".to_owned(), true)
        ]
    );
}

#[test]
fn a_new_file_stays_inside_the_flake() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("taken.yaml"), "").unwrap();

    for name in [
        "",
        "/etc/passwd",
        "../up.yaml",
        "a/../../b",
        "secrets/",
        "a\nb",
    ] {
        assert!(
            matches!(new_file(dir.path(), name), Err(SecretsError::BadName)),
            "{name:?}"
        );
    }

    assert!(matches!(
        new_file(dir.path(), "taken.yaml"),
        Err(SecretsError::Exists(_))
    ));
    assert_eq!(
        new_file(dir.path(), " secrets/new.yaml ").unwrap(),
        dir.path().join("secrets/new.yaml")
    );
}

/// Runs the script with a program in place of sops that logs its arguments and ends with `code`.
fn run_script(action: SopsAction, files: &[&str], code: i32) -> (String, String) {
    let dir = tempfile::tempdir().unwrap();
    let sops = dir.path().join("it's sops");
    std::fs::write(
        &sops,
        format!("#!/bin/sh\necho \"$(pwd) $*\" >> log\nexit {code}\n"),
    )
    .unwrap();
    std::fs::set_permissions(&sops, std::fs::Permissions::from_mode(0o755)).unwrap();

    let files: Vec<_> = files.iter().map(PathBuf::from).collect();
    let shown = Command::new("sh")
        .arg("-c")
        .arg(script(&sops, action, dir.path(), &files))
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();

    let log = std::fs::read_to_string(dir.path().join("log")).unwrap();
    let here = dir.path().canonicalize().unwrap();

    (
        log.replace(&*here.to_string_lossy(), "DIR"),
        String::from_utf8(shown.stdout).unwrap(),
    )
}

#[test]
fn every_file_is_edited_in_the_flake_folder_and_an_unchanged_one_is_no_failure() {
    let (log, shown) = run_script(SopsAction::Edit, &["/f/a.yaml", "/f/$(b) 'c'.yaml"], 200);

    assert_eq!(log, "DIR /f/a.yaml\nDIR /f/$(b) 'c'.yaml\n");
    assert!(!shown.contains("Failed") && !shown.contains("Press Enter"));
}

#[test]
fn a_failure_stays_on_the_screen_and_the_next_file_still_opens() {
    let (log, shown) = run_script(SopsAction::Edit, &["/f/a", "/f/b"], 128);

    assert_eq!(log.lines().count(), 2);
    assert!(shown.contains("Failed (exit 128)") && shown.contains("Press Enter"));
}

#[test]
fn the_result_of_new_recipients_can_be_read() {
    let (log, shown) = run_script(SopsAction::UpdateKeys, &["/f/a"], 0);

    assert_eq!(log, "DIR updatekeys /f/a\n");
    assert!(shown.contains("Press Enter"));
}
