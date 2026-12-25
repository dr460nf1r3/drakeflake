use super::*;

type Edit = fn(&mut DeployOptions);

fn names(names: &[&str]) -> Vec<NodeName> {
    names.iter().map(|name| name.parse().unwrap()).collect()
}

fn args(options: &DeployOptions) -> Vec<String> {
    apply_args(&names(&["alpha"]), options).unwrap()
}

/// The flags between the fixed head and the `--on <nodes> <goal>` tail.
fn flags(options: &DeployOptions) -> Vec<String> {
    let all = args(options);
    all.get(4..all.len() - 3).unwrap().to_vec()
}

#[test]
fn the_defaults_pass_only_the_fixed_flags_the_nodes_and_switch() {
    assert_eq!(
        apply_args(&names(&["alpha", "beta"]), &DeployOptions::default()).unwrap(),
        [
            "--color",
            "never",
            "apply",
            "--verbose",
            "--on",
            "alpha,beta",
            "switch"
        ]
    );
}

#[test]
fn a_deploy_without_nodes_is_refused() {
    assert_eq!(apply_args(&[], &DeployOptions::default()), Err(NoNodes));
}

#[test]
fn every_goal_is_the_last_word() {
    for (goal, word) in [
        (Goal::Build, "build"),
        (Goal::Push, "push"),
        (Goal::Switch, "switch"),
        (Goal::Boot, "boot"),
        (Goal::Test, "test"),
        (Goal::DryActivate, "dry-activate"),
        (Goal::UploadKeys, "upload-keys"),
    ] {
        let options = DeployOptions {
            goal,
            ..DeployOptions::default()
        };

        assert_eq!(args(&options).last().map(String::as_str), Some(word));
    }
}

#[test]
fn each_switch_adds_its_own_flag() {
    let cases: [(Edit, &str); 9] = [
        (|options| options.show_trace = true, "--show-trace"),
        (|options| options.impure = true, "--impure"),
        (|options| options.keep_result = true, "--keep-result"),
        (|options| options.upload_keys = false, "--no-keys"),
        (|options| options.reboot = true, "--reboot"),
        (|options| options.substitute = false, "--no-substitute"),
        (|options| options.gzip = false, "--no-gzip"),
        (
            |options| options.force_replace_unknown_profiles = true,
            "--force-replace-unknown-profiles",
        ),
        (
            |options| options.build_on_target = BuildOnTarget::Always,
            "--build-on-target",
        ),
    ];

    for (edit, flag) in cases {
        let mut options = DeployOptions::default();
        edit(&mut options);

        assert_eq!(flags(&options), [flag]);
    }
}

/// colmena exits with "--no-keys cannot be used when the goal is to upload keys".
#[test]
fn keys_only_never_passes_no_keys() {
    let options = DeployOptions {
        goal: Goal::UploadKeys,
        upload_keys: false,
        ..DeployOptions::default()
    };

    assert_eq!(
        args(&options),
        [
            "--color",
            "never",
            "apply",
            "--verbose",
            "--on",
            "alpha",
            "upload-keys"
        ]
    );
}

#[test]
fn build_on_target_never_overrides_the_hive() {
    let options = DeployOptions {
        build_on_target: BuildOnTarget::Never,
        ..DeployOptions::default()
    };

    assert_eq!(flags(&options), ["--no-build-on-target"]);
}

#[test]
fn numbers_and_the_evaluator_pass_their_value_unless_they_are_colmenas_default() {
    let options = DeployOptions {
        parallel: 0,
        eval_node_limit: 4,
        evaluator: Evaluator::Streaming,
        ..DeployOptions::default()
    };

    assert_eq!(
        flags(&options),
        [
            "--evaluator",
            "streaming",
            "--parallel",
            "0",
            "--eval-node-limit",
            "4"
        ]
    );

    let defaults = DeployOptions {
        parallel: DEFAULT_PARALLEL,
        eval_node_limit: 0,
        evaluator: Evaluator::Chunked,
        ..DeployOptions::default()
    };

    assert_eq!(flags(&defaults), Vec::<String>::new());
}

#[test]
fn nix_options_are_separate_items_in_their_order() {
    let options = DeployOptions {
        nix_options: vec![
            NixOption::new("max-jobs", "4").unwrap(),
            NixOption::new("builders", "ssh://builder x86_64-linux").unwrap(),
        ],
        ..DeployOptions::default()
    };

    assert_eq!(
        flags(&options),
        [
            "--nix-option",
            "max-jobs",
            "4",
            "--nix-option",
            "builders",
            "ssh://builder x86_64-linux"
        ]
    );
}

#[test]
fn nix_option_names_and_values_that_could_change_the_argv_are_refused() {
    for (name, value) in [
        ("", "1"),
        ("-v", "1"),
        ("max jobs", "1"),
        ("max_jobs", "1"),
        ("max-jobs;", "1"),
        ("max-jobs", "--impure"),
        ("max-jobs", "1\n--impure"),
    ] {
        assert_eq!(NixOption::new(name, value), Err(Refused), "{name} {value}");
    }

    NixOption::new("substituters", "").unwrap();
}

#[test]
fn options_read_from_json_reject_unknown_keys_values_and_bad_nix_options() {
    let read = |json: &str| serde_json::from_str::<DeployOptions>(json);

    assert_eq!(read("{}").unwrap(), DeployOptions::default());
    assert_eq!(
        read(r#"{"goal":"dry_activate","build_on_target":"never"}"#).unwrap(),
        DeployOptions {
            goal: Goal::DryActivate,
            build_on_target: BuildOnTarget::Never,
            ..DeployOptions::default()
        }
    );
    read(r#"{"goal":"reboot"}"#).unwrap_err();
    read(r#"{"verbose":true}"#).unwrap_err();
    read(r#"{"nix_options":[{"name":"-x","value":"1"}]}"#).unwrap_err();
}

#[test]
fn options_survive_a_round_trip_through_json() {
    let options = DeployOptions {
        goal: Goal::Boot,
        evaluator: Evaluator::Streaming,
        nix_options: vec![NixOption::new("cores", "2").unwrap()],
        ..DeployOptions::default()
    };

    let json = serde_json::to_string(&options).unwrap();

    assert_eq!(
        serde_json::from_str::<DeployOptions>(&json).unwrap(),
        options
    );
}

#[test]
fn a_reboot_is_passed_only_with_a_goal_that_survives_it() {
    for (goal, passed) in [
        (Goal::Switch, true),
        (Goal::Boot, true),
        (Goal::Test, false),
        (Goal::DryActivate, false),
        (Goal::Build, false),
        (Goal::UploadKeys, false),
    ] {
        let options = DeployOptions {
            goal,
            reboot: true,
            ..DeployOptions::default()
        };

        assert_eq!(
            flags(&options).contains(&"--reboot".to_owned()),
            passed,
            "{goal:?}"
        );
    }
}

#[test]
fn a_reboot_and_a_goal_it_would_undo_never_stay_together() {
    let set = |goal, reboot| Choice { goal, reboot };
    let nothing = Choice::default();
    let on = set(None, Some(true));

    for (before, change, implied) in [
        (set(Some(Goal::Test), None), on, set(Some(Goal::Boot), None)),
        (
            set(Some(Goal::UploadKeys), None),
            on,
            set(Some(Goal::Boot), None),
        ),
        (set(Some(Goal::Switch), None), on, nothing),
        (set(Some(Goal::Boot), None), on, nothing),
        (nothing, on, nothing),
        (set(Some(Goal::Test), None), set(None, Some(false)), nothing),
        (
            on,
            set(Some(Goal::DryActivate), None),
            set(None, Some(false)),
        ),
        (on, set(Some(Goal::Boot), None), nothing),
        (nothing, set(Some(Goal::Test), None), nothing),
    ] {
        assert_eq!(before.implied_by(change), implied, "{before:?} {change:?}");
    }
}
