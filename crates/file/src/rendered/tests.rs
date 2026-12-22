use std::fs;
use std::path::{Path, PathBuf};

use drakeflake_plan::{HEADER, STATE_PREFIX};

use super::{Rendered, RenderedFile, write_plan};
use crate::file_list::FILES_PREFIX;

fn entry_only() -> Rendered {
    Rendered {
        entry: HEADER.to_owned(),
        parts: Vec::new(),
    }
}

fn entry_text() -> String {
    format!("{HEADER}{STATE_PREFIX}{{}}\n")
}

fn create(root: &Path, files: &[(&str, &str)]) {
    for (path, text) in files {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
}

/// Plans `drakeflake.nix` in `root` with its dedicated `drakeflake` folder and no file list.
fn stale_parts(root: &Path) -> Vec<PathBuf> {
    let entry = root.join("drakeflake.nix");
    write_plan(&entry, entry_only(), None, Some(Path::new("drakeflake")))
        .unwrap()
        .remove
}

fn removed_after(previous: &str) -> Vec<PathBuf> {
    let entry = Path::new("/f/e.nix");
    write_plan(
        entry,
        entry_only(),
        Some(previous),
        Some(Path::new("parts")),
    )
    .unwrap()
    .remove
}

#[test]
fn without_a_file_list_only_generated_parts_below_the_entry_go() {
    let temp = tempfile::tempdir().unwrap();
    let parts = temp.path().join("drakeflake");
    create(
        &parts,
        &[
            ("a.nix", HEADER),
            ("area/b.nix", HEADER),
            (".git/c.nix", HEADER),
            ("mine.nix", "{ }"),
            ("README", HEADER),
            (".gitkeep", ""),
        ],
    );

    assert_eq!(
        stale_parts(temp.path()),
        [parts.join("a.nix"), parts.join("area/b.nix")]
    );
}

#[test]
fn an_empty_file_list_removes_nothing() {
    let temp = tempfile::tempdir().unwrap();
    let parts = temp.path().join("drakeflake");
    fs::create_dir_all(&parts).unwrap();
    fs::write(parts.join("a.nix"), HEADER).unwrap();

    let previous = format!("{HEADER}{FILES_PREFIX}[]\n");
    let plan = write_plan(
        &temp.path().join("drakeflake.nix"),
        entry_only(),
        Some(&previous),
        Some(Path::new("drakeflake")),
    )
    .unwrap();

    assert_eq!(plan.remove, Vec::<PathBuf>::new());
}

#[test]
fn a_folder_entry_at_the_flake_root_leaves_other_hosts_alone() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let entry = entry_text();
    create(
        root,
        &[
            ("default.nix", HEADER),
            ("boot.nix", HEADER),
            ("flake.nix", "{ }"),
            ("hosts/b/drakeflake.nix", &entry),
            ("hosts/b/drakeflake/area/x.nix", HEADER),
            ("hosts/c/default.nix", &entry),
            ("hosts/c/net.nix", HEADER),
        ],
    );

    for previous in [None, Some(entry.as_str())] {
        let plan = write_plan(&root.join("default.nix"), entry_only(), previous, None).unwrap();
        assert_eq!(plan.remove, Vec::<PathBuf>::new());
    }
}

#[test]
fn a_parts_folder_never_lists_entries_their_folders_or_symlinks() {
    let temp = tempfile::tempdir().unwrap();
    let parts = temp.path().join("drakeflake");
    let entry = entry_text();
    create(
        &parts,
        &[
            ("stale.nix", HEADER),
            ("entry.nix", &entry),
            ("hosts/b/drakeflake.nix", &entry),
            ("hosts/b/beside.nix", HEADER),
            ("hosts/b/drakeflake/part.nix", HEADER),
        ],
    );
    create(temp.path(), &[("outside/x.nix", HEADER)]);
    std::os::unix::fs::symlink(temp.path().join("outside/x.nix"), parts.join("link.nix")).unwrap();
    std::os::unix::fs::symlink(temp.path().join("outside"), parts.join("linked")).unwrap();

    assert_eq!(stale_parts(temp.path()), [parts.join("stale.nix")]);
}

#[test]
fn a_state_line_after_a_long_line_still_marks_an_entry() {
    let temp = tempfile::tempdir().unwrap();
    let parts = temp.path().join("drakeflake");
    let long = "x".repeat(10_000);
    let nested = format!("{HEADER}# {long}\n{STATE_PREFIX}{{}}\n");
    let part = format!("{HEADER}# {long}\n{{ }}\n");
    create(
        &parts,
        &[
            ("b/entry.nix", &nested),
            ("b/part.nix", HEADER),
            ("a.nix", &part),
        ],
    );

    assert_eq!(stale_parts(temp.path()), [parts.join("a.nix")]);
}

#[test]
fn an_unreadable_parts_folder_is_reported() {
    let temp = tempfile::tempdir().unwrap();
    fs::write(temp.path().join("drakeflake"), "not a folder").unwrap();

    let error = write_plan(
        &temp.path().join("drakeflake.nix"),
        entry_only(),
        None,
        Some(Path::new("drakeflake")),
    )
    .unwrap_err();

    assert_eq!(
        error.io_kind(),
        Some(std::io::ErrorKind::NotADirectory),
        "{error}"
    );

    let missing = write_plan(
        &temp.path().join("other.nix"),
        entry_only(),
        None,
        Some(Path::new("other")),
    )
    .unwrap();

    assert_eq!(missing.remove, Vec::<PathBuf>::new());
}

#[test]
fn plans_remove_parts_the_new_entry_no_longer_has() {
    let previous = format!("{HEADER}{FILES_PREFIX}[\"parts/a.nix\",\"parts/b.nix\"]\n");
    let rendered = Rendered {
        entry: HEADER.to_owned(),
        parts: vec![RenderedFile {
            path: PathBuf::from("parts/a.nix"),
            text: HEADER.to_owned(),
        }],
    };

    let plan = write_plan(
        Path::new("/f/e.nix"),
        rendered,
        Some(&previous),
        Some(Path::new("parts")),
    )
    .unwrap();

    assert_eq!(
        plan.write.keys().collect::<Vec<_>>(),
        [Path::new("/f/e.nix"), Path::new("/f/parts/a.nix")]
    );
    assert_eq!(plan.remove, [PathBuf::from("/f/parts/b.nix")]);
}

#[test]
fn a_tampered_file_list_names_nothing_outside_the_flake() {
    let previous = format!(
        "{HEADER}{FILES_PREFIX}[\"../outside.nix\",\"/etc/passwd.nix\",\"./x.nix\",\"\",\"ok/part.nix\"]\n"
    );

    assert_eq!(removed_after(&previous), [PathBuf::from("/f/ok/part.nix")]);
}

#[test]
fn a_file_list_in_a_foreign_file_is_not_followed() {
    let previous = format!("# mine\n{FILES_PREFIX}[\"a.nix\"]\n");

    assert_eq!(removed_after(&previous), Vec::<PathBuf>::new());
}
