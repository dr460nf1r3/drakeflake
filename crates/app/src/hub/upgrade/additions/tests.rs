use drakeflake_evaluate::cache::HOME_OPTIONS_SUFFIX;
use drakeflake_exec::testing::{ScriptedRunner, success};
use drakeflake_store::Reason;

use super::*;

const OPTIONS: &str = r#"{
  "programs.git.enable": {}, "programs.git.lfs": {}, "programs.vim.enable": {}
}"#;
const VALUES: &str = r#"{ "programs.git.enable": { "v": true, "u": ["/etc/nixos/a.nix"] } }"#;

fn cache() -> (tempfile::TempDir, Cache) {
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::at(dir.path().join("host"));

    cache.write(OPTIONS_FILE, OPTIONS).unwrap();
    cache.write(VALUES_FILE, VALUES).unwrap();
    (dir, cache)
}

fn found(options: NewOptions) -> Vec<(String, Reason)> {
    let NewOptions::Found(found) = options else {
        panic!("{options:?}");
    };

    found
        .into_iter()
        .map(|addition| (addition.name.to_string(), addition.reason))
        .collect()
}

fn read_with(cache: &Cache, compared: Compared<'_>, answers: Vec<&str>) -> NewOptions {
    let answers = answers.into_iter().map(|text| Ok(success(text))).collect();
    let (_, exec) = ScriptedRunner::answering(answers);
    let target = Target {
        flake: "github:example/system".to_owned(),
        host: "alpha".into(),
        ..Target::default()
    };

    read(&Nix::new(exec), &target, cache, compared)
}

#[test]
fn the_current_inputs_are_compared_with_those_before_the_last_update() {
    let (_dir, cache) = cache();

    let before = read_with(&cache, Compared::BeforeLastUpdate, Vec::new());
    assert!(matches!(before, NewOptions::NothingOlder), "{before:?}");

    cache
        .write_list(&before_file(OPTIONS_FILE), &["programs.git.enable"])
        .unwrap();

    assert_eq!(
        found(read_with(&cache, Compared::BeforeLastUpdate, Vec::new())),
        [(
            "programs.git.lfs".to_owned(),
            Reason::InUse("programs.git".to_owned())
        )]
    );
}

#[test]
fn another_lock_is_compared_with_the_loaded_options_of_the_system_and_the_users() {
    let (_dir, cache) = cache();
    let alice = UserName::from("alice".to_owned());
    let files = HomeFiles::of(&alice);
    assert!(files.docs.ends_with(HOME_OPTIONS_SUFFIX));

    cache.write_list(HOME_USERS_FILE, &[&alice]).unwrap();
    cache.write(&files.docs, "{}").unwrap();
    cache
        .write(
            &files.values,
            r#"{ "home-manager.users.alice.home.packages": { "v": [{ "_drakeflakeDrv": "claude-desktop-1.2" }] } }"#,
        )
        .unwrap();

    let system = r#"{ "programs": { "programs.git": {
      "programs.git.sign": { "_drakeflakeOption": "programs.git.sign", "type": "boolean" } } } }"#;

    let home = r#"{ "programs": {
      "programs.claude-desktop.enable": { "_drakeflakeOption": "programs.claude-desktop.enable", "type": "boolean" } } }"#;

    let lock = Path::new("/tmp/flake.lock");
    let options = read_with(&cache, Compared::OtherLock(Some(lock)), vec![system, home]);

    assert_eq!(
        found(options),
        [
            (
                "programs.git.sign".to_owned(),
                Reason::InUse("programs.git".to_owned())
            ),
            (
                "home-manager.users.alice.programs.claude-desktop.enable".to_owned(),
                Reason::Installed("claude-desktop".to_owned())
            ),
        ]
    );
}

#[test]
fn only_modules_in_use_and_unknown_neighbours_are_read_again() {
    let older = [
        "programs.git.enable",
        "programs.git.lfs.enable",
        "programs.vim.enable",
        "boot.loader.timeout",
        "boot.kernel",
    ]
    .map(str::to_owned)
    .into();

    let wanted = wanted(
        &older,
        "",
        &[
            "programs.git.enable",
            "programs.git.lfs.enable",
            "boot.loader.timeout",
        ],
    );

    let path =
        |parts: &[&str]| -> Vec<String> { parts.iter().map(|&part| part.to_owned()).collect() };

    assert_eq!(
        wanted,
        Wanted {
            roots: vec![path(&["boot", "loader"]), path(&["programs", "git"])],
            groups: vec![
                Group {
                    at: path(&["boot"]),
                    known: path(&["kernel", "loader"]),
                },
                Group {
                    at: path(&["programs"]),
                    known: path(&["git", "vim"]),
                },
                Group {
                    at: path(&["services"]),
                    known: Vec::new(),
                },
            ],
        }
    );
}

#[test]
fn the_version_is_no_part_of_a_package_name() {
    assert_eq!(package_name("claude-desktop-1.2.3"), "claude-desktop");
    assert_eq!(package_name("7zip"), "7zip");
}
