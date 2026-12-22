use super::*;
use crate::Config;

#[test]
fn defaults_follow_the_spec() {
    let deploy = FleetDeploy::default();

    assert_eq!(deploy.goal, DeployGoal::Switch);
    assert_eq!(deploy.parallel, 10);
    assert_eq!(deploy.eval_node_limit, 0);
    assert_eq!(deploy.build_on_target, BuildOnTarget::Hive);
    assert_eq!(deploy.evaluator, Evaluator::Chunked);
    assert!(deploy.upload_keys && deploy.substitute && deploy.gzip);
    assert!(!deploy.keep_result && !deploy.show_trace && !deploy.impure);
    assert!(!deploy.force_replace_unknown_profiles);
    assert_eq!(deploy.nix_options, []);
}

#[test]
fn the_deploy_table_reads_every_key() {
    let config: Config = toml::from_str(
        "[fleet.deploy]\ngoal = \"dry_activate\"\nparallel = 0\neval_node_limit = 3\nbuild_on_target = \"never\"\nkeep_result = true\nupload_keys = false\nsubstitute = false\ngzip = false\nforce_replace_unknown_profiles = true\nevaluator = \"streaming\"\nshow_trace = true\nimpure = true\n\n[[fleet.deploy.nix_options]]\nname = \"max-jobs\"\nvalue = \"4\"\n",
    )
    .unwrap();

    assert_eq!(
        config.fleet.deploy,
        FleetDeploy {
            goal: DeployGoal::DryActivate,
            parallel: 0,
            eval_node_limit: 3,
            build_on_target: BuildOnTarget::Never,
            keep_result: true,
            upload_keys: false,
            substitute: false,
            gzip: false,
            force_replace_unknown_profiles: true,
            evaluator: Evaluator::Streaming,
            show_trace: true,
            impure: true,
            nix_options: vec![DeployNixOption {
                name: "max-jobs".to_owned(),
                value: "4".to_owned(),
            }],
            ..FleetDeploy::default()
        }
    );
}

#[test]
fn unknown_words_and_keys_are_rejected_on_load() {
    for text in [
        "[fleet.deploy]\ngoal = \"reboot\"\n",
        "[fleet.deploy]\nbuild_on_target = \"sometimes\"\n",
        "[fleet.deploy]\nevaluator = \"lazy\"\n",
        "[fleet.deploy]\nverbose = true\n",
    ] {
        toml::from_str::<Config>(text).unwrap_err();
    }
}

#[test]
fn a_changed_table_survives_saving() {
    let mut config = Config::default();
    config.fleet.deploy.goal = DeployGoal::Boot;
    config.fleet.deploy.nix_options.push(DeployNixOption {
        name: "cores".to_owned(),
        value: "2".to_owned(),
    });

    let text = toml::to_string(&config).unwrap();

    assert_eq!(toml::from_str::<Config>(&text).unwrap(), config);
}
