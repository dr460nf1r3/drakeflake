use super::super::test_support::console_lines;
use super::*;

#[test]
fn nothing_runs_without_a_command_or_a_system() {
    let hub = Arc::new(Hub::default());

    assert_eq!(
        Exclusive::detached(&hub).stream_command(&[], Path::new("/")),
        Outcome::Failed
    );
    assert_eq!(console_lines(&hub), vec!["Nothing to run."]);

    assert!(matches!(
        hub.rebuild_only(Mode::Switch),
        Err(HubError::NoTarget)
    ));
    assert!(!hub.operations().is_running());
}

#[test]
fn a_review_needs_a_local_flake() {
    let hub = Arc::new(Hub::default());
    let remote = Target {
        flake: "github:me/config".to_owned(),
        host: "laptop".into(),
        ..Target::default()
    };

    assert_eq!(
        Exclusive::detached(&hub).rebuild_with_review(&remote, Mode::Switch),
        Outcome::Failed
    );
    assert_eq!(
        console_lines(&hub),
        vec!["Reviewing a rebuild needs a local flake directory."]
    );
}

#[test]
fn an_activation_is_announced_before_it_runs() {
    let hub = Arc::new(Hub::default());
    let command = ["sh", "-c", "echo hidden"].map(arg);

    assert_eq!(
        Exclusive::detached(&hub).stream_quiet(
            "Switching to generation 7…",
            &command,
            Path::new("/")
        ),
        Outcome::Succeeded
    );
    assert_eq!(
        console_lines(&hub),
        vec!["Switching to generation 7…", "Finished successfully."]
    );
}

#[test]
fn builds_keep_the_result_link_out_of_the_flake() {
    let target = BuildTarget {
        installable: "/home/me/config#laptop",
        system: System::NixOs,
        flake_dir: Path::new("/home/me/config"),
    };

    let work = Path::new("/home/me/.cache/drakeflake/build");

    let with_nh = build_run(Some(PathBuf::from("/bin/nh")), None, target, work).unwrap();
    assert_eq!(with_nh.cwd, Path::new("/home/me/config"));
    assert_eq!(with_nh.out_link, work.join("result"));
    assert!(
        with_nh
            .args
            .ends_with(&[arg("--out-link"), arg(work.join("result"))])
    );

    for system in [System::NixOs, System::Darwin] {
        let rebuild = PathBuf::from(format!("/bin/{}", system.rebuild_program()));
        let without_nh = build_run(
            None,
            Some(rebuild.clone()),
            BuildTarget { system, ..target },
            work,
        );

        assert_eq!(
            without_nh,
            Some(BuildRun {
                program: rebuild,
                args: vec![arg("build"), arg("--flake"), arg("/home/me/config#laptop")],
                cwd: work.to_path_buf(),
                out_link: work.join("result"),
            })
        );
    }

    assert_eq!(build_run(None, None, target, work), None);
}
