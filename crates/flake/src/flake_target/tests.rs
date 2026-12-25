use super::*;

mod references;

#[test]
fn host_and_flake_validation() {
    validate_host("dragons-strix").unwrap();
    assert!(validate_host("bad\"host").is_err());
    assert!(validate_host("").is_err());

    let target = Target {
        flake: "/etc/nixos".into(),
        host: "laptop".into(),
        ..Default::default()
    };

    assert_eq!(
        target.config_ref().unwrap(),
        "/etc/nixos#nixosConfigurations.\"laptop\""
    );
    assert_eq!(
        Target {
            flake: "/etc/nix-darwin".into(),
            host: "mac".into(),
            kind: SystemKind::Darwin,
        }
        .config_ref()
        .unwrap(),
        "/etc/nix-darwin#darwinConfigurations.\"mac\""
    );
    Target {
        flake: "/etc/nixos#x".into(),
        host: "a".into(),
        ..Default::default()
    }
    .config_ref()
    .unwrap_err();
    Target::default().config_ref().unwrap_err();
}

#[test]
fn local_dirs() {
    assert_eq!(
        local_flake_dir("/etc/nixos"),
        Some(PathBuf::from("/etc/nixos"))
    );
    assert_eq!(
        local_flake_dir("git+file:///home/me/cfg?ref=main"),
        Some(PathBuf::from("/home/me/cfg"))
    );
    assert_eq!(
        local_flake_dir("git+file:///srv/my%20cfg?rev=abc"),
        Some(PathBuf::from("/srv/my cfg"))
    );
    assert_eq!(
        local_flake_dir("/srv/100%20"),
        Some(PathBuf::from("/srv/100%20"))
    );
    assert_eq!(local_flake_dir("github:owner/repo"), None);
    assert_eq!(
        local_flake_dir(" path:/srv/cfg?dir=hosts "),
        Some(PathBuf::from("/srv/cfg/hosts"))
    );
    assert_eq!(
        local_flake_dir("git+file:///srv/cfg?ref=main&dir=hosts/laptop#box"),
        Some(PathBuf::from("/srv/cfg/hosts/laptop"))
    );
    assert_eq!(
        local_flake_dir("path:/srv/cfg?dir=/etc"),
        Some(PathBuf::from("/srv/cfg")),
        "an absolute dir would leave the flake"
    );
    assert_eq!(
        local_flake_dir("/srv/cfg#box"),
        Some(PathBuf::from("/srv/cfg"))
    );

    assert_eq!(local_flake_dir("./cfg"), None);
    assert_eq!(local_flake_dir("path:cfg"), None);
    if let Some(home) = drakeflake_fs::home_dir() {
        assert_eq!(local_flake_dir("~/nixos"), Some(home.join("nixos")));
    }

    assert_eq!(flake_ref(" path:/srv/cfg "), "/srv/cfg");
    assert_eq!(flake_ref(" github:o/r "), "github:o/r");
}

#[test]
fn odd_flake_references_and_host_names_are_refused() {
    for flake in [
        "",
        "   ",
        "/etc/nixos#box",
        "/etc/nixos\n--impure",
        "/x\u{7}",
        "--impure",
        " -x",
        "./cfg",
        "../cfg",
        "cfg/sub",
        "path:cfg",
    ] {
        assert!(validate_flake(flake).is_err(), "{flake:?}");
    }

    assert!(matches!(
        validate_flake("./cfg").unwrap_err(),
        FlakeError::InvalidFlake(FlakeProblem::RelativePath)
    ));

    validate_flake(" github:o/r?dir=x ").unwrap();

    for host in [
        "web-1",
        "box_2",
        "host.example.org",
        "alice@host.example.org",
    ] {
        validate_host(host).unwrap();
    }

    for host in ["a b", "a\"b", "${x}", "höst", "a\\b"] {
        assert!(validate_host(host).is_err(), "{host:?}");
    }
}

#[test]
fn flake_root_normalization() {
    let root = std::env::temp_dir().join(format!("drakeflake-flake-root-{}", std::process::id()));
    std::fs::create_dir_all(root.join("devshells/inner")).unwrap();
    std::fs::write(root.join("flake.nix"), "{ outputs = _: { }; }").unwrap();

    let root_text = root.to_string_lossy().into_owned();
    assert_eq!(normalize_flake(&root_text), root_text);
    assert_eq!(
        normalize_flake(&root.join("devshells/inner").to_string_lossy()),
        root_text
    );
    assert_eq!(normalize_flake("github:owner/repo"), "github:owner/repo");
    assert_eq!(normalize_flake(" /nonexistent-dir "), "/nonexistent-dir");

    std::fs::remove_dir_all(&root).ok();
}

#[test]
fn get_flake_ref_resolves_symlinks() {
    let root = std::env::temp_dir().join(format!("drakeflake-flake-link-{}", std::process::id()));
    let target = root.join("real");
    std::fs::create_dir_all(&target).unwrap();
    let canonical = target.canonicalize().unwrap();

    #[cfg(unix)]
    {
        let link = root.join("link");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        assert_eq!(
            flake_ref(&link.to_string_lossy()),
            canonical.to_string_lossy()
        );
    }

    assert_eq!(flake_ref(" /nonexistent-dir "), "/nonexistent-dir");
    assert_eq!(flake_ref("github:owner/repo"), "github:owner/repo");

    std::fs::remove_dir_all(&root).ok();
}

fn repository(name: &str) -> (tempfile::TempDir, PathBuf) {
    let root = tempfile::tempdir().unwrap();
    let repository = root.path().canonicalize().unwrap().join(name);
    std::fs::create_dir_all(repository.join(".git")).unwrap();
    std::fs::create_dir_all(repository.join("hosts/my hive")).unwrap();

    (root, repository)
}

/// A plain path makes `getFlake` copy the whole folder to the store, with every ignored file.
#[test]
fn a_folder_in_a_git_work_tree_is_read_through_git() {
    let (_root, repository) = repository("cfg");
    let text = repository.to_str().unwrap();

    assert_eq!(folder_ref(&repository), format!("git+file://{text}"));
    assert_eq!(flake_ref(text), format!("git+file://{text}"));
    assert_eq!(
        folder_ref(&repository.join("hosts/my hive")),
        format!("git+file://{text}?dir=hosts/my%20hive")
    );
}

#[test]
fn a_path_in_a_git_reference_is_percent_encoded() {
    let (root, repository) = repository("a b+c?d#e%f\u{fc}");
    let parent = root.path().canonicalize().unwrap();

    assert_eq!(
        folder_ref(&repository),
        format!(
            "git+file://{}/a%20b%2Bc%3Fd%23e%25f%C3%BC",
            parent.to_str().unwrap()
        )
    );
}

#[test]
fn a_linked_folder_of_a_repository_is_resolved_first() {
    let (root, repository) = repository("cfg");
    let link = root.path().join("link");
    std::os::unix::fs::symlink(repository.join("hosts"), &link).unwrap();

    assert_eq!(
        folder_ref(&link),
        format!("git+file://{}?dir=hosts", repository.to_str().unwrap())
    );
}

/// The `.git` of a linked work tree is a file, and a shallow clone has to be named as one.
#[test]
fn linked_work_trees_and_shallow_clones_are_git_folders_too() {
    let (_root, shallow) = repository("cfg");
    std::fs::write(shallow.join(".git/shallow"), "").unwrap();

    let text = shallow.to_str().unwrap();
    assert_eq!(folder_ref(&shallow), format!("git+file://{text}?shallow=1"));
    assert_eq!(
        folder_ref(&shallow.join("hosts")),
        format!("git+file://{text}?dir=hosts&shallow=1")
    );

    let linked = tempfile::tempdir().unwrap();
    std::fs::write(linked.path().join(".git"), "gitdir: /srv/cfg/.git").unwrap();
    assert!(folder_ref(linked.path()).starts_with("git+file://"));
}

#[test]
fn a_folder_without_git_stays_a_path() {
    let root = tempfile::tempdir().unwrap();
    let plain = root.path().canonicalize().unwrap();
    let text = plain.to_str().unwrap();
    std::fs::write(plain.join("flake.nix"), "{ outputs = _: { }; }").unwrap();

    assert_eq!(folder_ref(&plain), text);
    assert_eq!(
        normalize_flake(&format!("path:{text}")),
        format!("path:{text}")
    );
}

#[test]
fn a_path_reference_in_a_git_work_tree_is_read_through_git() {
    let (_root, repository) = repository("cfg");
    let text = repository.to_str().unwrap();
    std::fs::write(repository.join("hosts/flake.nix"), "{ outputs = _: { }; }").unwrap();

    assert_eq!(
        flake_ref(&format!("path:{text}")),
        format!("git+file://{text}")
    );

    for reference in [
        format!(" path:{text}?dir=hosts "),
        format!("path:{text}/hosts"),
    ] {
        assert_eq!(normalize_flake(&reference), format!("{text}/hosts"));
    }
}

#[test]
fn same_flake_resolves_symlinks() {
    let root = std::env::temp_dir().join(format!("drakeflake-flake-same-{}", std::process::id()));
    let target = root.join("real");
    std::fs::create_dir_all(&target).unwrap();
    let link = root.join("link");

    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&target, &link).unwrap();
        assert!(same_flake(
            &link.to_string_lossy(),
            &target.to_string_lossy()
        ));
    }

    assert!(same_flake("/etc/nixos", "/etc/nixos"));
    assert!(same_flake(" /etc/nixos ", "/etc/nixos"));
    assert!(!same_flake("/etc/nixos", "/etc/nix-darwin"));
    assert!(!same_flake("github:owner/repo", "github:owner/other"));
    assert!(!same_flake("/nonexistent-a", "/nonexistent-b"));

    std::fs::remove_dir_all(&root).ok();
}

#[cfg(unix)]
#[test]
fn a_flake_that_resolves_to_a_non_utf8_folder_is_refused() {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt as _;

    let root = tempfile::tempdir().unwrap();
    let odd = root.path().join(OsString::from_vec(vec![b'f', 0xff, b'x']));
    let link = root.path().join("link");

    if std::fs::create_dir_all(&odd).is_err() {
        return;
    }

    std::os::unix::fs::symlink(&odd, &link).unwrap();

    let err = validate_flake(link.to_str().unwrap()).unwrap_err();

    assert!(
        matches!(err, FlakeError::InvalidFlake(FlakeProblem::NotUtf8)),
        "{err}"
    );
    validate_flake(root.path().to_str().unwrap()).unwrap();
}

#[cfg(unix)]
#[test]
fn a_path_without_a_utf8_form_is_told_apart() {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt as _;

    let odd = PathBuf::from(OsString::from_vec(vec![b'/', 0xff]));

    assert!(lacks_text_form(&odd, None));
    assert!(lacks_text_form(Path::new("/etc/nixos"), Some(&odd)));
    assert!(!lacks_text_form(Path::new("/etc/nixos"), None));
    assert!(!lacks_text_form(
        Path::new("/etc/nixos"),
        Some(Path::new("/etc/nixos"))
    ));
}

#[test]
fn system_kinds_display_their_names() {
    assert_eq!(SystemKind::NixOs.to_string(), "nixos");
    assert_eq!(SystemKind::Darwin.to_string(), "darwin");
    assert_eq!(SystemKind::Home.to_string(), "home");
    assert_eq!(
        serde_json::to_string(&SystemKind::Home).unwrap(),
        r#""home""#
    );
}

#[test]
fn the_name_of_a_home_is_quoted_with_its_at_sign_and_dots() {
    let target = Target {
        flake: "/flake".to_owned(),
        host: "bob@beta.example".into(),
        kind: SystemKind::Home,
    };

    assert_eq!(
        target.config_ref().unwrap(),
        "/flake#homeConfigurations.\"bob@beta.example\""
    );
}
