use super::*;
use crate::hub::system::NhFeatures;
use crate::hub::test_support::texts;

const fn request(keep: u32, days: u32, optimise: Optimise) -> CleanupRequest {
    CleanupRequest {
        retention: Retention { keep, days },
        shells: DevShells::Clean,
        optimise,
    }
}

#[test]
fn kept_dev_shells_need_the_option_this_nh_has() {
    let spare = CleanupRequest {
        shells: DevShells::Keep,
        ..request(5, 3, Optimise::Skip)
    };

    let last = |no_direnv: bool| {
        let elevation = NhElevation {
            program: None,
            features: NhFeatures {
                no_direnv,
                ..NhFeatures::default()
            },
        };

        texts(&clean_args(spare, elevation, Confirm::Ask)).pop()
    };

    assert_eq!(last(true).as_deref(), Some("--no-direnv"));
    assert_eq!(last(false).as_deref(), Some("--no-gcroots"));
}

#[test]
fn nh_clean_arguments() {
    let modern = NhFeatures {
        elevation_strategy: true,
        diff: true,
        no_direnv: true,
    };

    let none = NhElevation {
        program: None,
        features: modern,
    };

    let pkexec = NhElevation {
        program: Some(Path::new("/run/wrappers/bin/pkexec")),
        features: modern,
    };

    assert_eq!(
        texts(&clean_args(
            request(0, 7, Optimise::Run),
            none,
            Confirm::Ask
        ))
        .join(" "),
        "clean all --keep 1 --keep-since 7d --ask --optimise"
    );
    assert_eq!(
        texts(&clean_args(
            request(0, 7, Optimise::Run),
            none,
            Confirm::Skip
        ))
        .join(" "),
        "clean all --keep 1 --keep-since 7d --optimise"
    );
    assert!(
        clean_args(request(5, 3, Optimise::Skip), pkexec, Confirm::Ask)
            .ends_with(&[arg("--elevation-strategy"), arg("/run/wrappers/bin/pkexec")])
    );

    let old_nh = NhElevation {
        features: NhFeatures::default(),
        ..pkexec
    };

    assert!(
        !clean_args(request(5, 3, Optimise::Skip), old_nh, Confirm::Ask)
            .contains(&arg("--elevation-strategy")),
        "an older nh does not know the option"
    );
}

#[test]
fn the_live_store_has_no_more_free_space_than_its_size() {
    let tried = tempfile::tempdir().unwrap();
    for name in ["hello", "xterm"] {
        std::os::unix::fs::symlink(format!("/nix/store/abc-{name}"), tried.path().join(name))
            .unwrap();
    }

    let usage = usage_in(Some(tried.path()), SystemKind::native());
    assert!(
        usage.space.is_none_or(|space| space.total >= space.free),
        "{usage:?}"
    );
    assert_eq!(usage.tried, 2);
    assert_eq!(usage_in(None, SystemKind::native()).tried, 0);
}

#[test]
fn tried_links_are_removed_and_counted() {
    let dir = tempfile::tempdir().unwrap();
    let tried = dir.path().join("try");
    std::fs::create_dir_all(tried.join("folder")).unwrap();
    for name in ["hello", "xterm"] {
        std::os::unix::fs::symlink(format!("/nix/store/abc-{name}"), tried.join(name)).unwrap();
    }

    assert_eq!(list(&tried).map(Iterator::count), Some(3));
    assert_eq!(remove_links(&tried), 2, "a folder is not a link");
    assert!(tried.join("folder").is_dir());
    std::fs::symlink_metadata(tried.join("hello")).unwrap_err();
    assert_eq!(remove_links(&dir.path().join("missing")), 0);
}

fn profile(dir: &Path, name: &str, generations: u32) -> PathBuf {
    let link = |file: String, target: String| {
        std::os::unix::fs::symlink(target, dir.join(file)).unwrap();
    };

    for number in 1..=generations {
        link(
            format!("{name}-{number}-link"),
            format!("/nix/store/{name}-{number}"),
        );
    }

    link(name.to_owned(), format!("{name}-{generations}-link"));

    dir.join(name)
}

#[test]
fn the_fallback_cleans_every_own_profile_and_spares_a_system_in_use() {
    let dir = tempfile::tempdir().unwrap();

    let reach = Reach::Profiles {
        profiles: vec![
            profile(dir.path(), "system", 4),
            profile(dir.path(), "home-manager", 2),
            profile(dir.path(), "single", 1),
        ],
        spared: vec!["/nix/store/system-2".to_owned()],
    };

    let tomorrow = now() + drakeflake_closure::DAY;

    let retention = Retention { keep: 1, days: 0 };

    assert_eq!(
        fallback::doomed(&reach, retention, tomorrow),
        vec![
            (dir.path().join("system"), vec![3, 1]),
            (dir.path().join("home-manager"), vec![1]),
        ]
    );
    assert_eq!(
        fallback::doomed(&Reach::Nh { spared: Vec::new() }, retention, tomorrow),
        vec![]
    );
}

#[test]
fn the_fallback_names_the_profile_and_its_generations() {
    let command = delete_command(
        &[arg("/run/wrappers/bin/pkexec")],
        Path::new("/nix/store/abc-nix/bin/nix-env"),
        Path::new("/nix/var/nix/profiles/system"),
        &[4, 2],
    );

    assert_eq!(
        texts(&command).join(" "),
        "/run/wrappers/bin/pkexec /nix/store/abc-nix/bin/nix-env --profile /nix/var/nix/profiles/system --delete-generations 4 2"
    );
}

#[test]
fn an_unknown_store_size_reads_as_zero_bytes() {
    let usage = Usage {
        space: None,
        generations: 3,
        tried: 1,
    };

    assert_eq!(
        serde_json::to_value(&usage).unwrap(),
        serde_json::json!({ "total": 0_u64, "free": 0_u64, "generations": 3_usize, "tried": 1_usize })
    );
}

#[test]
fn a_cancelled_cleanup_is_no_success() {
    assert_eq!(ended(Outcome::Succeeded, true), Outcome::Cancelled);
    assert_eq!(ended(Outcome::Succeeded, false), Outcome::Succeeded);
    assert_eq!(ended(Outcome::Failed, true), Outcome::Failed);
}
