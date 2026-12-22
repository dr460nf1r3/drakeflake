use std::path::{Path, PathBuf};
use std::rc::Rc;

use drakeflake_plan::{HEADER, STATE_PREFIX, ValidatedPlan, WritePlan};

use super::refusals::plan_json;
use super::{ANYONE, apply_json};
use crate::error::HelperError;
use crate::{MAX_INPUT_BYTES, secure};

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();

    names.sort();
    names
}

fn folder() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let root = secure::canonical(dir.path()).unwrap();
    (dir, root)
}

fn validated(writes: &[(&Path, &str)], removes: &[&Path]) -> ValidatedPlan {
    let plan = WritePlan {
        entry: writes
            .first()
            .map(|(path, _)| path.to_path_buf())
            .unwrap_or_default(),
        write: writes
            .iter()
            .map(|(path, text)| (path.to_path_buf(), format!("{HEADER}{text}")))
            .collect(),
        remove: removes.iter().map(|path| path.to_path_buf()).collect(),
    };

    plan.validate_local().unwrap()
}

#[test]
fn a_failed_swap_restores_the_files_already_replaced() {
    let (_dir, root) = folder();
    let first = root.join("a.nix");
    std::fs::write(&first, HEADER).unwrap();

    let staged = [
        (first.as_path(), "new"),
        (root.join("b.nix").as_path(), "new"),
        (root.join("c.nix").as_path(), "new"),
    ]
    .map(|(path, text)| {
        secure::stage_path(
            &mut secure::Folders::default(),
            path,
            text.as_bytes(),
            ANYONE,
        )
        .unwrap()
    });

    let last = staged.last().unwrap();
    rustix::fs::unlinkat(&last.dir, last.temp.as_str(), rustix::fs::AtFlags::empty()).unwrap();

    secure::swap_all(&staged).unwrap_err();

    assert_eq!(std::fs::read_to_string(&first).unwrap(), HEADER);
    assert_eq!(names(&root), ["a.nix"]);
}

#[test]
fn a_plan_that_cannot_be_staged_changes_nothing() {
    let (_dir, root) = folder();
    let first = root.join("a.nix");
    std::fs::write(&first, HEADER).unwrap();
    let alias = root.join("alias");
    std::fs::create_dir_all(&alias).unwrap();

    let plan = validated(&[(&first, "new"), (&alias.join("b.nix"), "new")], &[]);

    // Swapped for a symlink after validation, as a racing caller would.
    std::fs::remove_dir(&alias).unwrap();
    std::os::unix::fs::symlink(&root, &alias).unwrap();

    secure::apply_plan(&plan, ANYONE).unwrap_err();

    assert_eq!(std::fs::read_to_string(&first).unwrap(), HEADER);
    assert_eq!(names(&root), ["a.nix", "alias"]);
}

#[test]
fn a_plan_swaps_in_everything_and_removes_afterwards() {
    let (_dir, root) = folder();
    let old = root.join("old.nix");
    std::fs::write(&old, HEADER).unwrap();
    let part = root.join("part.nix");
    let entry = root.join("entry.nix");

    let plan = validated(&[(&part, "p"), (&entry, "e")], &[&old]);
    secure::apply_plan(&plan, ANYONE).unwrap();

    assert_eq!(names(&root), ["entry.nix", "part.nix"]);
}

#[test]
fn two_spellings_of_one_file_are_refused() {
    let (_dir, root) = folder();
    std::fs::write(root.join("flake.nix"), "{ outputs = _: { }; }").unwrap();
    let plain = root.join("a.nix");
    let alias = root.join("alias");
    std::os::unix::fs::symlink(&root, &alias).unwrap();
    let through_alias = alias.join("a.nix");
    let other = format!("{HEADER}# other\n");

    let result = apply_json(
        &plan_json(&[(&plain, HEADER), (&through_alias, &other)], &[]),
        ANYONE,
    );

    assert!(matches!(result, Err(HelperError::Refused(_))), "{result:?}");
    assert!(!plain.exists());
}

#[test]
fn a_file_cannot_be_written_and_removed_in_one_plan() {
    let (_dir, root) = folder();
    std::fs::write(root.join("flake.nix"), "{ outputs = _: { }; }").unwrap();
    let file = root.join("a.nix");

    let result = apply_json(&plan_json(&[(&file, HEADER)], &[&file]), ANYONE);

    assert!(matches!(result, Err(HelperError::Refused(_))), "{result:?}");
    assert!(!file.exists());
}

#[test]
fn an_oversized_plan_is_reported_as_too_large() {
    let filler = "x".repeat(usize::try_from(MAX_INPUT_BYTES).unwrap());

    assert!(matches!(
        apply_json(
            &format!("{{\"write\": {{}}, \"remove\": [], \"pad\": \"{filler}\"}}"),
            ANYONE
        ),
        Err(HelperError::PlanTooLarge)
    ));
}

#[test]
fn the_entry_file_is_swapped_in_last() {
    let (_dir, root) = folder();
    std::fs::write(root.join("flake.nix"), "{ outputs = _: { }; }").unwrap();
    let entry = root.join("a-entry.nix");
    let part = root.join("z-part.nix");
    let entry_text = format!("{HEADER}{STATE_PREFIX}{{}}\n{{ }}\n");
    let part_text = format!("{HEADER}{{ }}\n");

    apply_json(
        &plan_json(&[(&entry, &entry_text), (&part, &part_text)], &[]),
        ANYONE,
    )
    .unwrap();

    assert_eq!(names(&root), ["a-entry.nix", "flake.nix", "z-part.nix"]);
}

#[test]
fn a_pipe_as_the_lock_file_is_refused_instead_of_blocking() {
    let (_dir, root) = folder();
    let pipe = root.join("pipe.lock");

    if !std::process::Command::new("mkfifo")
        .arg(&pipe)
        .status()
        .is_ok_and(|status| status.success())
    {
        return;
    }

    let owner = rustix::process::getuid();

    secure::read_user_file(&pipe, 1024, Some(owner)).unwrap_err();
}

#[test]
fn a_failed_swap_puts_the_removed_files_back() {
    let (_dir, root) = folder();
    let removed = root.join("old.nix");
    std::fs::write(&removed, HEADER).unwrap();

    let staged = [root.join("a.nix"), root.join("b.nix")].map(|path| {
        secure::stage_path(&mut secure::Folders::default(), &path, b"new", ANYONE).unwrap()
    });

    let last = staged.last().unwrap();
    rustix::fs::unlinkat(&last.dir, last.temp.as_str(), rustix::fs::AtFlags::empty()).unwrap();

    secure::commit(
        &mut secure::Folders::default(),
        &staged,
        core::slice::from_ref(&removed),
        ANYONE,
    )
    .unwrap_err();

    assert_eq!(std::fs::read_to_string(&removed).unwrap(), HEADER);
    assert_eq!(names(&root), ["old.nix"]);
}

#[test]
fn a_failed_removal_changes_nothing() {
    let (_dir, root) = folder();
    let target = root.join("a.nix");
    std::fs::write(&target, HEADER).unwrap();
    let removed = root.join("old.nix");
    std::fs::write(&removed, HEADER).unwrap();
    std::fs::write(root.join("blocker"), "").unwrap();

    let staged =
        [secure::stage_path(&mut secure::Folders::default(), &target, b"new", ANYONE).unwrap()];

    let removals = [removed.clone(), root.join("blocker/x.nix")];

    secure::commit(&mut secure::Folders::default(), &staged, &removals, ANYONE).unwrap_err();

    assert_eq!(std::fs::read_to_string(&target).unwrap(), HEADER);
    assert_eq!(std::fs::read_to_string(&removed).unwrap(), HEADER);
    assert_eq!(names(&root), ["a.nix", "blocker", "old.nix"]);
}

#[test]
fn an_existing_file_keeps_its_permission_bits() {
    use std::os::unix::fs::PermissionsExt as _;

    let (_dir, root) = folder();
    let private = root.join("private.nix");
    std::fs::write(&private, HEADER).unwrap();

    // The Nix build sandbox refuses the setuid bit.
    if std::fs::set_permissions(&private, std::fs::Permissions::from_mode(0o4600)).is_err() {
        std::fs::set_permissions(&private, std::fs::Permissions::from_mode(0o600)).unwrap();
    }

    let fresh = root.join("fresh.nix");

    let plan = validated(&[(&private, "p"), (&fresh, "f")], &[]);
    secure::apply_plan(&plan, ANYONE).unwrap();

    let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o7777;
    assert_eq!(mode(&private), 0o600);
    assert_eq!(mode(&fresh), 0o644);
}

#[test]
fn only_a_removal_that_happened_takes_its_folder() {
    let (_dir, root) = folder();
    let kept = root.join("kept");
    let emptied = root.join("emptied");
    std::fs::create_dir_all(&kept).unwrap();
    std::fs::create_dir_all(&emptied).unwrap();
    std::fs::write(emptied.join("old.nix"), HEADER).unwrap();
    let entry = root.join("entry.nix");

    let plan = validated(
        &[(&entry, "e")],
        &[&kept.join("absent.nix"), &emptied.join("old.nix")],
    );

    secure::apply_plan(&plan, ANYONE).unwrap();

    assert_eq!(names(&root), ["entry.nix", "kept"]);
}

#[test]
fn a_removal_whose_folder_is_gone_is_skipped() {
    let (_dir, root) = folder();
    std::fs::write(root.join("flake.nix"), "{ outputs = _: { }; }").unwrap();
    let entry = root.join("entry.nix");
    let entry_text = format!("{HEADER}{STATE_PREFIX}{{}}\n{{ }}\n");

    apply_json(
        &plan_json(&[(&entry, &entry_text)], &[&root.join("gone/x.nix")]),
        ANYONE,
    )
    .unwrap();

    assert_eq!(names(&root), ["entry.nix", "flake.nix"]);
}

#[test]
fn files_in_one_folder_share_its_descriptor() {
    let (_dir, root) = folder();
    let mut folders = secure::Folders::default();

    let staged: Vec<_> = (0_u16..300)
        .map(|n| {
            let path = root.join(format!("f{n}.nix"));
            secure::stage_path(&mut folders, &path, b"new", ANYONE).unwrap()
        })
        .collect();

    let first = staged.first().unwrap();
    assert!(staged.iter().all(|file| Rc::ptr_eq(&file.dir, &first.dir)));
    secure::commit(&mut folders, &staged, &[], ANYONE).unwrap();
    assert_eq!(names(&root).len(), 300);
}
