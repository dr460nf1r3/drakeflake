use super::*;

const HEAD: &str = "--color never apply --verbose";

type Case = (&'static str, Vec<(NodeName, NodeOptions)>, Vec<String>);

fn base() -> NodeOptions {
    NodeOptions::from(&DeployOptions::default())
}

fn node(name: &str, edit: fn(&mut NodeOptions)) -> (NodeName, NodeOptions) {
    let mut options = base();
    edit(&mut options);
    (name.parse().unwrap(), options)
}

fn lines(nodes: &[(NodeName, NodeOptions)]) -> Vec<String> {
    apply_runs(nodes, &DeployOptions::default())
        .unwrap()
        .iter()
        .map(|run| run.args.join(" "))
        .collect()
}

#[test]
fn nodes_with_equal_options_share_a_run_and_this_machine_builds_first() {
    let cases: [Case; 4] = [
        (
            "all equal",
            vec![node("alpha", |_| {}), node("beta", |_| {})],
            vec![format!("{HEAD} --on alpha,beta switch")],
        ),
        (
            "built here first",
            vec![
                node("alpha", |opts| opts.build_on_target = BuildOnTarget::Always),
                node("beta", |opts| opts.build_on_target = BuildOnTarget::Never),
                node("gamma", |_| {}),
            ],
            vec![
                format!("{HEAD} --no-build-on-target --on beta switch"),
                format!("{HEAD} --build-on-target --on alpha switch"),
                format!("{HEAD} --on gamma switch"),
            ],
        ),
        (
            "a goal and a switch per node",
            vec![
                node("gamma", |opts| opts.goal = Goal::Boot),
                node("alpha", |opts| opts.upload_keys = false),
                node("beta", |opts| opts.goal = Goal::Boot),
            ],
            vec![
                format!("{HEAD} --no-keys --on alpha switch"),
                format!("{HEAD} --on gamma,beta boot"),
            ],
        ),
        (
            "every per node flag",
            vec![node("alpha", |opts| {
                opts.substitute = false;
                opts.gzip = false;
                opts.force_replace_unknown_profiles = true;
                opts.goal = Goal::Test;
            })],
            vec![format!(
                "{HEAD} --no-substitute --no-gzip --force-replace-unknown-profiles --on alpha test"
            )],
        ),
    ];

    for (name, nodes, expected) in cases {
        assert_eq!(lines(&nodes), expected, "{name}");
    }
}

#[test]
fn run_wide_options_reach_every_run_and_per_node_ones_are_replaced() {
    let run_wide = DeployOptions {
        parallel: 2,
        goal: Goal::Boot,
        upload_keys: false,
        ..DeployOptions::default()
    };

    let runs = apply_runs(&[node("alpha", |_| {})], &run_wide).unwrap();

    assert_eq!(
        runs[0].args.join(" "),
        format!("{HEAD} --parallel 2 --on alpha switch")
    );
    assert_eq!(runs[0].options, base());
}

#[test]
fn runs_without_nodes_are_refused() {
    assert_eq!(apply_runs(&[], &DeployOptions::default()), Err(NoNodes));
}

#[test]
fn node_options_read_and_write_the_per_node_fields_only() {
    let options = DeployOptions {
        goal: Goal::Test,
        gzip: false,
        show_trace: true,
        ..DeployOptions::default()
    };

    let node = NodeOptions::from(&options);

    assert_eq!(node.goal, Goal::Test);
    assert!(!node.gzip);
    assert!(!node.over(&DeployOptions::default()).show_trace);
    assert_eq!(node.over(&options), options);
}

#[test]
fn a_reboot_gets_its_own_run_and_flag() {
    assert_eq!(
        lines(&[
            node("alpha", |opts| opts.reboot = true),
            node("beta", |_| {})
        ]),
        [
            format!("{HEAD} --reboot --on alpha switch"),
            format!("{HEAD} --on beta switch")
        ]
    );
}

/// colmena would reboot after a test or a dry activation, which undoes the one and wastes the other.
#[test]
fn a_reboot_with_a_goal_it_would_undo_is_dropped_and_shares_the_run() {
    let test_with_reboot = |opts: &mut NodeOptions| {
        opts.goal = Goal::Test;
        opts.reboot = true;
    };

    let runs = apply_runs(
        &[
            node("alpha", test_with_reboot),
            node("beta", |opts| opts.goal = Goal::Test),
        ],
        &DeployOptions::default(),
    )
    .unwrap();

    assert_eq!(runs.len(), 1);
    assert_eq!(
        runs[0].args.join(" "),
        format!("{HEAD} --on alpha,beta test")
    );
    assert!(!runs[0].options.reboot);
}

#[test]
fn keys_only_shares_a_run_whatever_its_keys_switch_says() {
    let keys_only = |opts: &mut NodeOptions| opts.goal = Goal::UploadKeys;
    let no_keys = |opts: &mut NodeOptions| {
        opts.goal = Goal::UploadKeys;
        opts.upload_keys = false;
    };

    assert_eq!(
        lines(&[node("alpha", keys_only), node("beta", no_keys)]),
        [format!("{HEAD} --on alpha,beta upload-keys")]
    );
}

#[test]
fn only_goals_that_run_the_new_system_get_a_health_check() {
    let with = |goal, reboot| NodeOptions {
        goal,
        reboot,
        ..base()
    };

    for (options, expected) in [
        (with(Goal::Switch, false), true),
        (with(Goal::Test, false), true),
        (with(Goal::Boot, false), false),
        (with(Goal::Boot, true), true),
        (with(Goal::Build, true), false),
        (with(Goal::UploadKeys, false), false),
    ] {
        assert_eq!(options.runs_new_system(), expected, "{options:?}");
    }
}

#[test]
fn the_canary_goes_first_and_the_rest_follows_in_waves() {
    let nodes = ["alpha", "beta", "gamma", "delta"].map(|name| node(name, |_| {}));
    let options = DeployOptions {
        wave_size: 2,
        canary: vec!["gamma".to_owned(), "gone".to_owned()],
        ..DeployOptions::default()
    };

    let runs = apply_runs(&nodes, &options).unwrap();
    let waves: Vec<(usize, Vec<&str>)> = runs
        .iter()
        .map(|run| (run.wave, run.nodes.iter().map(NodeName::as_str).collect()))
        .collect();

    assert_eq!(
        waves,
        [
            (0, vec!["gamma"]),
            (1, vec!["alpha", "beta"]),
            (2, vec!["delta"])
        ]
    );
}

#[test]
fn a_safety_timer_replaces_only_the_activation_of_a_switch() {
    let nodes = [
        node("alpha", |_| {}),
        node("beta", |opts| opts.goal = Goal::Boot),
        node("gamma", |opts| opts.upload_keys = false),
    ];

    let options = DeployOptions {
        safety_timer: true,
        ..DeployOptions::default()
    };

    let runs = apply_runs(&nodes, &options).unwrap();

    let shown: Vec<(String, Option<String>)> = runs
        .iter()
        .map(|run| {
            let keys = match &run.activation {
                Activation::SafetyTimer { keys } => keys.as_ref().map(|keys| keys.join(" ")),
                Activation::Colmena => Some("colmena".to_owned()),
            };

            (run.args.join(" "), keys)
        })
        .collect();

    assert_eq!(
        shown,
        [
            (
                format!("{HEAD} --no-keys --on alpha dry-activate"),
                Some(format!("{HEAD} --on alpha upload-keys"))
            ),
            (format!("{HEAD} --on beta boot"), Some("colmena".to_owned())),
            (format!("{HEAD} --no-keys --on gamma dry-activate"), None),
        ]
    );
}
