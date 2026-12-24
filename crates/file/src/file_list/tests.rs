use std::path::{Path, PathBuf};

use drakeflake_plan::HEADER;

use super::{FILES_PREFIX, generated_files, listed_parts};

#[test]
fn a_tampered_file_list_names_nothing_outside_the_flake() {
    let previous = format!(
        "{HEADER}{FILES_PREFIX}[\"../outside.nix\",\"/etc/passwd.nix\",\"./x.nix\",\"\",\"ok/part.nix\"]\n"
    );

    assert_eq!(
        generated_files(&previous),
        Some(vec![PathBuf::from("ok/part.nix")])
    );
}

#[test]
fn a_corrupt_or_late_file_list_is_no_list() {
    let corrupt = format!("{HEADER}{FILES_PREFIX}[\"a.nix\"\n");
    assert_eq!(generated_files(&corrupt), None);

    let late = format!("{HEADER}{}{FILES_PREFIX}[]\n", "#\n".repeat(10));
    assert_eq!(generated_files(&late), None);
}

#[test]
fn listed_parts_lie_beside_the_entry_of_a_generated_file() {
    let list = format!("{FILES_PREFIX}[\"parts/a.nix\"]\n");
    let entry = Path::new("/f/default.nix");

    assert_eq!(
        listed_parts(entry, &format!("{HEADER}{list}")),
        Some(vec![PathBuf::from("/f/parts/a.nix")])
    );
    assert_eq!(listed_parts(entry, HEADER), None);
    assert_eq!(listed_parts(entry, &format!("# mine\n{list}")), None);
}
