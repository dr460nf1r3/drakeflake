use super::*;
use crate::hub::system::NhFeatures;
use crate::hub::test_support::texts;

#[test]
fn nh_clean_arguments() {
    let modern = NhFeatures {
        elevation_strategy: true,
        diff: true,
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
            Retention { keep: 0, days: 7 },
            Optimise::Run,
            none,
            Confirm::Ask
        ))
        .join(" "),
        "clean all --keep 1 --keep-since 7d --ask --optimise"
    );
    assert_eq!(
        texts(&clean_args(
            Retention { keep: 0, days: 7 },
            Optimise::Run,
            none,
            Confirm::Skip
        ))
        .join(" "),
        "clean all --keep 1 --keep-since 7d --optimise"
    );
    assert!(
        clean_args(
            Retention { keep: 5, days: 3 },
            Optimise::Skip,
            pkexec,
            Confirm::Ask
        )
        .ends_with(&[arg("--elevation-strategy"), arg("/run/wrappers/bin/pkexec")])
    );

    let old_nh = NhElevation {
        features: NhFeatures::default(),
        ..pkexec
    };

    assert!(
        !clean_args(
            Retention { keep: 5, days: 3 },
            Optimise::Skip,
            old_nh,
            Confirm::Ask
        )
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

    let usage = usage_in(Some(tried.path()));
    assert!(
        usage.space.is_none_or(|space| space.total >= space.free),
        "{usage:?}"
    );
    assert_eq!(usage.tried, 2);
    assert_eq!(usage_in(None).tried, 0);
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

fn generation(id: u32, days_old: u64) -> generations::Generation {
    generations::Generation {
        id,
        path: PathBuf::from(format!("/nix/store/{id}-system")),
        date: Some(100 * fallback::DAY - days_old * fallback::DAY),
        version: None,
        kernel: None,
        specialisations: Vec::new(),
        current: false,
        running: false,
        running_specialisation: None,
        booted: false,
    }
}

#[test]
fn the_fallback_keeps_the_newest_and_the_recent_generations() {
    let now = 100 * fallback::DAY;
    let mut listed: Vec<_> = (1..=6)
        .map(|id| generation(id, 12 - u64::from(id) * 2))
        .collect();

    listed.reverse();

    assert_eq!(
        fallback::doomed(&listed, Retention { keep: 2, days: 5 }, now),
        vec![3, 2, 1]
    );
    assert_eq!(
        fallback::doomed(&listed, Retention { keep: 0, days: 0 }, now),
        vec![5, 4, 3, 2, 1],
        "the newest always stays"
    );
    assert_eq!(
        fallback::doomed(&listed, Retention { keep: 10, days: 0 }, now),
        Vec::<u32>::new()
    );
    assert_eq!(
        fallback::doomed(&listed, Retention { keep: 1, days: 30 }, now),
        Vec::<u32>::new()
    );
}

#[test]
fn the_fallback_never_deletes_the_running_booted_or_undated_generation() {
    let now = 100 * fallback::DAY;
    let mut listed: Vec<_> = (1..=5).map(|id| generation(id, 50)).collect();
    listed[0].running = true;
    listed[1].booted = true;
    listed[2].current = true;
    listed[3].date = None;

    assert_eq!(
        fallback::doomed(&listed, Retention { keep: 1, days: 1 }, now),
        Vec::<u32>::new()
    );
}

#[test]
fn the_fallback_deletes_from_the_system_profile_only() {
    let command = fallback::delete_command(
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
