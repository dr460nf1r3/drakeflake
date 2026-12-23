use drakeflake_exec::testing::{ScriptedRunner, success};
use drakeflake_render::OptionName;

use super::*;

#[test]
fn wanted_options_are_relative_to_their_tree() {
    let names = [
        "home-manager.users.nico.programs.git.enable".to_owned(),
        "home-manager.users.other.programs.git.enable".to_owned(),
        "services.openssh.enable".to_owned(),
    ];

    let locs = |tree: &OptionSource, asked: &[String]| {
        let asked: Vec<OptionName> = asked.iter().map(OptionName::from).collect();
        relative_wanted(tree, &asked)
            .into_iter()
            .map(|wanted| (wanted.name.to_owned(), wanted.loc))
            .collect::<Vec<_>>()
    };

    assert_eq!(
        locs(&OptionSource::HomeManager("nico".into()), &names),
        [
            (names[0].clone(), vec!["programs", "git", "enable"]),
            (names[1].clone(), vec![]),
            (names[2].clone(), vec![]),
        ]
        .map(|(name, loc)| (name, loc.into_iter().map(str::to_owned).collect::<Vec<_>>()))
    );
    assert_eq!(
        locs(&OptionSource::System, &names[2..]),
        [(
            names[2].clone(),
            vec![
                "services".to_owned(),
                "openssh".to_owned(),
                "enable".to_owned()
            ]
        )]
    );

    let dotted = ["home-manager.users.\"first.last\".home.stateVersion".to_owned()];
    assert_eq!(
        locs(&OptionSource::HomeManager("first.last".into()), &dotted),
        [(
            dotted[0].clone(),
            vec!["home".to_owned(), "stateVersion".to_owned()]
        )]
    );
}

#[test]
fn the_wanted_options_are_read_with_the_other_lock_and_carry_their_user() {
    let answer = r#"{ "programs": {
      "programs.git.sign": { "_drakeflakeOption": "programs.git.sign", "type": "boolean" } } }"#;

    let (runner, exec) = ScriptedRunner::answering(vec![Ok(success(answer))]);
    let target = Target {
        flake: "github:example/system".to_owned(),
        host: "alpha".into(),
        ..Target::default()
    };

    let docs = wanted_options_doc(
        &Nix::new(exec),
        &target,
        &OptionSource::HomeManager("alice".into()),
        &Wanted {
            roots: vec![vec!["programs".to_owned(), "git".to_owned()]],
            groups: Vec::new(),
        },
        Path::new("/tmp/other/flake.lock"),
    )
    .unwrap();

    let docs: Value = serde_json::from_str(&docs).unwrap();
    assert!(docs["home-manager.users.alice.programs.git.sign"].is_object());

    let calls = runner.calls();
    assert!(calls[0].has_arg("--reference-lock-file"));
    assert!(calls[0].has_arg("/tmp/other/flake.lock"));
}
