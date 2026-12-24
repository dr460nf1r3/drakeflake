use super::*;

#[test]
fn a_home_folder_is_written_out_for_nix() {
    let home = drakeflake_fs::home_dir().unwrap();
    let home = home.to_str().unwrap();
    let encoded = percent_encode(Path::new(home));

    for (reference, expanded) in [
        ("~/no-such-flake", format!("{home}/no-such-flake")),
        (
            " path:~/no-such-flake?dir=x ",
            format!("path:{encoded}/no-such-flake?dir=x"),
        ),
        (
            "git+file://~/no-such-flake?ref=main",
            format!("git+file://{encoded}/no-such-flake?ref=main"),
        ),
    ] {
        assert_eq!(normalize_flake(reference), expanded);
        assert!(same_flake(reference, &expanded), "{reference}");
    }

    assert_eq!(normalize_flake("/srv/~/cfg"), "/srv/~/cfg");
}

#[test]
fn a_git_reference_keeps_what_it_asks_for() {
    for reference in [
        "git+file:///srv/cfg?submodules=1",
        "git+file:///srv/cfg?ref=stable&dir=hosts",
    ] {
        assert_eq!(flake_ref(reference), reference);
    }
}

#[test]
fn a_plus_in_a_reference_is_part_of_the_name() {
    for reference in [
        "path:/srv/c++/cfg",
        "git+file:///srv/c%2B%2B/cfg",
        "path:/srv?dir=c++/cfg",
    ] {
        assert_eq!(
            local_flake_dir(reference),
            Some(PathBuf::from("/srv/c++/cfg")),
            "{reference}"
        );
    }
}

#[test]
fn files_of_a_store_copy_are_found_from_the_repository_root() {
    let (_root, repository) = repository("cfg");
    let flake = repository.join("hosts");

    assert_eq!(source_prefix(&repository), PathBuf::new());
    assert_eq!(source_prefix(&flake), PathBuf::from("hosts"));

    for (relative, file) in [
        ("hosts/alpha.nix", "hosts/alpha.nix"),
        ("modules/beta.nix", "modules/beta.nix"),
    ] {
        assert_eq!(
            source_file(&flake, Path::new(relative)),
            repository.join(file)
        );
    }

    let plain = tempfile::tempdir().unwrap();
    assert_eq!(source_prefix(plain.path()), PathBuf::new());
    assert_eq!(
        source_file(plain.path(), Path::new("alpha.nix")),
        plain.path().join("alpha.nix")
    );
}
