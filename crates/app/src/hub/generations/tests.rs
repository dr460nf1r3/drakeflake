use std::os::unix::fs::symlink;

use drakeflake_flake::{SystemKind, Target};
use serde_json::json;

use super::*;

fn system_profile(dir: &Path) -> (PathBuf, PathBuf, PathBuf) {
    let store = dir.join("store");
    let system_a = store.join("system-a");
    let gaming = store.join("system-a-gaming");
    let system_b = store.join("system-b");
    std::fs::create_dir_all(system_a.join("specialisation")).unwrap();
    std::fs::create_dir_all(&gaming).unwrap();
    std::fs::create_dir_all(&system_b).unwrap();
    std::fs::create_dir_all(store.join("abc-linux-6.6.1")).unwrap();
    std::fs::create_dir_all(store.join("def-firmware")).unwrap();
    symlink(&gaming, system_a.join("specialisation/gaming")).unwrap();
    symlink(
        store.join("abc-linux-6.6.1/bzImage"),
        system_a.join("kernel"),
    )
    .unwrap();
    symlink(store.join("def-firmware/bzImage"), system_b.join("kernel")).unwrap();

    let profiles = dir.join("profiles");
    let profile = profiles.join("system");
    std::fs::create_dir_all(&profiles).unwrap();
    symlink(&system_a, profiles.join("system-1-link")).unwrap();
    symlink(&system_b, profiles.join("system-2-link")).unwrap();
    symlink(store.join("collected"), profiles.join("system-3-link")).unwrap();
    symlink(&system_a, profiles.join("system-x-link")).unwrap();
    symlink(&system_a, profiles.join("home-manager-1-link")).unwrap();
    symlink("system-2-link", &profile).unwrap();

    (
        profile,
        system_a.canonicalize().unwrap(),
        gaming.canonicalize().unwrap(),
    )
}

#[test]
fn running_and_booted_systems_are_marked() {
    let dir = tempfile::tempdir().unwrap();
    let (profile, system_a, gaming) = system_profile(dir.path());

    let listed = generations_in(
        &profile,
        &Pointers {
            current: Some(2),
            running: Some(gaming),
            booted: Some(system_a.clone()),
        },
    );

    assert_eq!(
        listed.iter().map(|found| found.id).collect::<Vec<_>>(),
        vec![2, 1],
        "dangling links and other profiles are left out"
    );
    let (newest, oldest) = (&listed[0], &listed[1]);
    assert!(newest.current && !newest.running && !newest.booted);
    assert_eq!(newest.kernel.as_deref(), Some("firmware"));
    assert_eq!(newest.specialisations, Vec::<String>::new());
    assert!(!oldest.current && oldest.running && oldest.booted);
    assert_eq!(oldest.running_specialisation.as_deref(), Some("gaming"));
    assert_eq!(oldest.kernel.as_deref(), Some("Linux 6.6.1"));
    assert_eq!(oldest.path, system_a);

    let plain = generations_in(
        &profile,
        &Pointers {
            current: None,
            running: Some(system_a),
            booted: None,
        },
    );

    assert!(plain[1].running && plain[1].running_specialisation.is_none());
    assert!(!plain[0].running && !plain.iter().any(|found| found.current));
}

#[test]
fn missing_profiles_list_nothing() {
    let dir = tempfile::tempdir().unwrap();

    assert_eq!(
        list_generations(&dir.path().join("missing/system")),
        Vec::new()
    );
}

#[test]
fn generations_of_another_platform_are_not_touched() {
    let hub = Arc::new(Hub::default());
    let foreign = match SystemKind::native() {
        SystemKind::NixOs | SystemKind::Home => SystemKind::Darwin,
        SystemKind::Darwin => SystemKind::NixOs,
    };

    hub.session().update(|state| {
        state.target = Some(Target {
            flake: "/etc/nixos".to_owned(),
            host: "other".into(),
            kind: foreign,
        });
    });

    for action in [GenerationAction::Compare, GenerationAction::Switch] {
        assert!(
            matches!(
                hub.generation_action(1, action.clone()),
                Err(HubError::Invalid(reason)) if reason == "This machine's generations are not this host's."
            ),
            "{action:?}"
        );
    }

    assert!(!hub.operations().is_running());
}

#[test]
fn reads_profiles() {
    let dir = std::env::temp_dir().join(format!("drakeflake-generations-{}", std::process::id()));
    let system = dir.join("store-system");
    std::fs::create_dir_all(system.join("specialisation/gaming")).unwrap();
    std::fs::write(system.join("nixos-version"), "26.11.20261001\n").unwrap();
    let kernel_dir = dir.join("abc123-linux-7.2.8-cachyos");
    std::fs::create_dir_all(&kernel_dir).unwrap();
    symlink(kernel_dir.join("bzImage"), system.join("kernel")).unwrap();
    symlink(&system, dir.join("system-7-link")).unwrap();
    symlink(&system, dir.join("system-8-link")).unwrap();
    symlink("system-8-link", dir.join("system")).unwrap();

    let generations = list_generations(&dir.join("system"));
    std::fs::remove_dir_all(&dir).unwrap();

    assert_eq!(
        generations
            .iter()
            .map(|generation| generation.id)
            .collect::<Vec<_>>(),
        vec![8, 7]
    );
    assert!(generations[0].current && !generations[1].current);
    assert_eq!(generations[0].version.as_deref(), Some("26.11.20261001"));
    assert_eq!(
        generations[0].kernel.as_deref(),
        Some("Linux 7.2.8-cachyos")
    );
    assert_eq!(generations[0].specialisations, vec!["gaming".to_owned()]);
}

#[test]
fn generation_actions() {
    assert_eq!("compare".parse(), Ok(GenerationAction::Compare));
    assert_eq!("boot".parse(), Ok(GenerationAction::Boot));
    assert_eq!(
        "rm -rf".parse::<GenerationAction>(),
        Err(UnknownAction("rm -rf".to_owned()))
    );
}

#[test]
fn live_profiles_are_listed_newest_first_with_one_current() {
    let generations = list_generations(Path::new(SYSTEM_PROFILE));

    assert!(
        generations.windows(2).all(|pair| match pair {
            [newer, older] => newer.id > older.id,
            _ => true,
        }),
        "{generations:?}"
    );
    assert!(
        generations
            .iter()
            .filter(|generation| generation.current)
            .count()
            <= 1,
        "{generations:?}"
    );
}

#[test]
fn version_from_nixos_or_darwin() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(system_version(dir.path()), None);
    std::fs::write(dir.path().join("darwin-version"), "25.11.abcdef\n").unwrap();
    assert_eq!(system_version(dir.path()).as_deref(), Some("25.11.abcdef"));
    std::fs::write(dir.path().join("nixos-version"), "26.11.20261001").unwrap();
    assert_eq!(
        system_version(dir.path()).as_deref(),
        Some("26.11.20261001")
    );
}

#[test]
fn only_activations_have_a_mode() {
    assert_eq!(GenerationAction::Compare.mode(), None);
    assert_eq!(GenerationAction::Boot.mode(), Some(Mode::Boot));
    assert_eq!(
        GenerationAction::Specialisation("gaming".to_owned()).mode(),
        Some(Mode::Test),
        "switch would make it the default at boot"
    );
}

#[test]
fn only_a_specialisation_of_the_generation_is_activated() {
    let dir = tempfile::tempdir().unwrap();
    let (profile, _, _) = system_profile(dir.path());
    let generation = generation_by_id(&profile, 1).unwrap();
    let refused = |action: &str| refusal(&generation, &action.parse().unwrap());

    assert_eq!(refused("specialisation:gaming"), None);

    for name in ["", "travel", "../../store", "gaming/../gaming"] {
        assert_eq!(
            refused(&format!("specialisation:{name}")),
            Some(format!("Generation 1 has no specialisation \"{name}\"."))
        );
    }
}

#[test]
fn one_generation_is_found_by_its_number() {
    let dir = tempfile::tempdir().unwrap();
    let (profile, system_a, _) = system_profile(dir.path());

    let found = generation_by_id(&profile, 1).unwrap();
    assert_eq!((found.id, found.path.as_path()), (1, system_a.as_path()));
    assert!(generation_by_id(&profile, 2).is_some_and(|current| current.current));
    assert_eq!(generation_by_id(&profile, 3), None, "a collected system");
    assert_eq!(generation_by_id(&profile, 9), None);
}

#[test]
fn qml_gets_the_path_as_text() {
    use std::os::unix::ffi::OsStrExt as _;

    let dir = tempfile::tempdir().unwrap();
    let (profile, system_a, _) = system_profile(dir.path());
    let found = generation_by_id(&profile, 1).unwrap();
    assert_eq!(
        serde_json::to_value(&found).unwrap()["path"],
        system_a.to_string_lossy().as_ref()
    );

    let odd = Generation {
        path: PathBuf::from(std::ffi::OsStr::from_bytes(b"/nix/store/\xff-system")),
        ..found
    };

    assert_eq!(
        serde_json::to_value(&odd).unwrap()["path"],
        "/nix/store/\u{fffd}-system"
    );

    let unknown = serde_json::to_value(Generation {
        version: None,
        kernel: None,
        ..odd
    })
    .unwrap();

    assert_eq!(
        (&unknown["version"], &unknown["kernel"]),
        (&json!(""), &json!(""))
    );
}

#[test]
fn a_generation_in_use_is_not_deleted() {
    let dir = tempfile::tempdir().unwrap();
    let (profile, system_a, gaming) = system_profile(dir.path());

    let listed = |running: Option<PathBuf>, booted: Option<PathBuf>| {
        generations_in(
            &profile,
            &Pointers {
                current: Some(2),
                running,
                booted,
            },
        )
        .into_iter()
        .filter(Generation::is_in_use)
        .map(|generation| generation.id)
        .collect::<Vec<_>>()
    };

    assert_eq!(listed(None, None), [2], "the default at boot stays");
    assert_eq!(listed(Some(system_a.clone()), None), [2, 1]);
    assert_eq!(listed(None, Some(system_a)), [2, 1]);
    assert_eq!(
        listed(None, Some(gaming)),
        [2, 1],
        "booted through its specialisation"
    );
}
