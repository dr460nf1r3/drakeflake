use super::Projects;
use crate::{load_from, save_to};

#[test]
fn a_folder_is_kept_once_and_survives_a_save() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("config.toml");
    std::fs::write(&file, "[general]\nauto_commit = false\n").unwrap();

    let mut config = load_from(&file).unwrap();
    assert_eq!(config.projects, Projects::default());

    config.projects.add("/work/a \"b\"");
    config.projects.add("/work/a \"b\"");
    config.projects.add("/work/c");
    assert_eq!(config.projects.folders, ["/work/a \"b\"", "/work/c"]);
    save_to(&config, &file).unwrap();

    let mut read = load_from(&file).unwrap();
    assert_eq!(read, config);

    read.projects.remove("/work/a \"b\"");
    assert_eq!(read.projects.folders, ["/work/c"]);
}
