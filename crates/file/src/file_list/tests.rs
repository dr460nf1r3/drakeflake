use std::path::PathBuf;

use drakeflake_plan::HEADER;

use super::{FILES_PREFIX, generated_files};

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
