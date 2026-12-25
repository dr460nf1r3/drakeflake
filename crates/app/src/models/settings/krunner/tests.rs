use std::path::Path;

use super::*;

fn folders(own: &str, shared: &str) -> Vec<String> {
    data_folders(
        Some(own.into()),
        Some("/home/alice".into()),
        Some(shared.into()),
    )
    .into_iter()
    .map(|folder| folder.to_string_lossy().into_owned())
    .collect()
}

#[test]
fn the_own_folder_comes_before_the_shared_ones() {
    assert_eq!(
        folders("/data", "/run/current-system/sw/share:relative:/usr/share"),
        ["/data", "/run/current-system/sw/share", "/usr/share"]
    );
}

#[test]
fn unset_variables_mean_the_usual_folders() {
    assert_eq!(
        folders("", ""),
        ["/home/alice/.local/share", "/usr/local/share", "/usr/share"]
    );
}

#[test]
fn the_plugin_has_the_name_of_our_file() {
    let name = Path::new(PLUGIN).file_name().unwrap();
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");

    assert!(data.join(name).is_file());
}
