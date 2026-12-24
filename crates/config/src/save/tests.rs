use super::*;

fn refused(text: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    std::fs::write(&path, text).unwrap();

    let error = save_to(&Config::default(), &path).unwrap_err();

    assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
    format!("{error:#}")
}

#[test]
fn a_file_with_a_dropped_rule_is_not_overwritten() {
    let message = refused("[[layout.rules]]\nprefix = \"services\"\nfile = \"../x.nix\"\n");

    assert!(message.contains("(\"services\")"), "{message}");
    assert!(!message.contains("Fix or remove"), "{message}");
}

#[test]
fn a_file_with_unknown_keys_is_not_overwritten() {
    let message = refused(
        "future = 1\n[general]\nauto_commit = false\nnew_switch = true\n\n\
         [[layout.rules]]\nprefix = \"boot\"\nfile = \"boot.nix\"\nnote = \"x\"\n",
    );

    assert!(message.contains("future"), "{message}");
    assert!(message.contains("general.new_switch"), "{message}");
    assert!(message.contains("layout.rules[1].note"), "{message}");
    assert!(!message.contains("auto_commit"), "{message}");
}

#[test]
fn a_file_with_only_known_keys_is_replaced() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    std::fs::write(
        &path,
        "[general]\nauto_commit = false\n[nix]\nhost = \"box\"\n\n\
         [[layout.rules]]\nprefix = \"boot\"\nfile = \"boot.nix\"\n",
    )
    .unwrap();

    let config = crate::load_from(&path).unwrap();

    save_to(&config, &path).unwrap();
}

#[test]
fn an_unknown_key_in_an_old_nix_table_is_not_lost() {
    let message = refused("[nix]\nhost = \"box\"\nflak_path = \"/typo\"\n");

    assert!(message.contains("nix.flak_path"), "{message}");
    assert!(!message.contains("nix.host"), "{message}");
}

#[test]
fn an_empty_list_or_table_is_nothing_to_lose() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    std::fs::write(
        &path,
        "[fleet]\ntray_checks = []\n[fleet.deploy.flakes]\n[fleet.bootstrap.nodes]\n",
    )
    .unwrap();

    let config = crate::load_from(&path).unwrap();

    save_to(&config, &path).unwrap();
}
