use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;
use crate::flake_target::SystemKind;

fn owner() -> HomeOwner {
    HomeOwner {
        user: "alice".to_owned(),
        folder: "/home/alice".to_owned(),
        platform: this_platform(),
    }
}

#[test]
fn a_home_belongs_to_one_user_one_folder_and_one_platform() {
    let home = Some(Path::new("/home/alice"));

    assert!(owner().is(Some("alice"), home));
    assert!(owner().is(Some("alice"), Some(Path::new("/home/alice/"))));
    assert!(!owner().is(Some("bob"), home));
    assert!(!owner().is(None, home));
    assert!(!owner().is(Some("alice"), Some(Path::new("/home/bob"))));
    assert!(!owner().is(Some("alice"), None));

    let elsewhere = HomeOwner {
        platform: "riscv64-plan9".to_owned(),
        ..owner()
    };

    assert!(!elsewhere.is(Some("alice"), home));
}

#[test]
fn the_owner_is_read_from_the_named_configuration() {
    let (runner, exec) = ScriptedRunner::start(|_| {
        Ok(success(
            r#"{"folder":"/home/alice","platform":"x86_64-linux","user":"alice"}"#,
        ))
    });

    let target = Target {
        flake: "/flake".to_owned(),
        host: "alice@alpha".into(),
        kind: SystemKind::Home,
    };

    let found = home_owner(&Nix::new(exec), &target).unwrap();

    assert_eq!(
        (found.user.as_str(), found.platform.as_str()),
        ("alice", "x86_64-linux")
    );
    assert!(runner.calls()[0].has_arg("/flake#homeConfigurations.\"alice@alpha\""));
}
