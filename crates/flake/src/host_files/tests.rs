use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;

/// Recorded with the test flake, shortened. The second host stands for one without `graph`.
const ANSWER: &str = r#"{"testhost":["/nix/store/2s0-source/nixos/modules/config/console.nix","/nix/store/561-source/configuration.nix"],"other":null}"#;

#[test]
fn every_host_is_asked_at_once() {
    let (runner, exec) = ScriptedRunner::start(|_| Ok(success(ANSWER)));

    let target = Target {
        flake: "/flake".to_owned(),
        host: "testhost".into(),
        ..Target::default()
    };

    let found = host_files(&Nix::new(exec), &target).unwrap();

    assert_eq!(
        found[&HostName::from("testhost")].as_ref().unwrap()[1],
        "/nix/store/561-source/configuration.nix"
    );
    assert_eq!(found[&HostName::from("other")], None);
    assert!(runner.calls()[0].has_arg("/flake#nixosConfigurations"));
}
