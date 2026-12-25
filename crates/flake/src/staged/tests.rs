use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;
use crate::flake_target::SystemKind;

fn target(host: &str) -> Target {
    Target {
        flake: "github:example/system".to_owned(),
        host: host.into(),
        kind: SystemKind::NixOs,
    }
}

#[test]
fn the_generated_file_makes_way_for_the_staged_settings() {
    let text = staged_system(
        &target("alpha"),
        Path::new("/cache/${x}/settings.nix"),
        &[Path::new("sub/drakeflake.nix"), Path::new("a\"b")],
    )
    .unwrap();

    assert!(
        text.contains("getFlake \"github:example/system\""),
        "{text}"
    );
    assert!(
        text.contains("flake.nixosConfigurations.\"alpha\""),
        "{text}"
    );
    assert!(
        text.contains("[ \"sub/drakeflake.nix\" \"a\\\"b\" ]"),
        "{text}"
    );
    assert!(text.contains("\"/cache/\\${x}/settings.nix\""), "{text}");
}

#[test]
fn a_host_that_is_no_name_is_refused() {
    assert!(matches!(
        staged_system(&target("a\"; b"), Path::new("/s"), &[]),
        Err(FlakeError::InvalidHost(_))
    ));
}

#[test]
fn a_file_is_evaluated_once_and_then_built_by_its_derivation() {
    let (runner, exec) = ScriptedRunner::answering(vec![
        Ok(success("/nix/store/x-system.drv\n")),
        Ok(success("")),
        Ok(success(r#"{"a.b": 1}"#)),
    ]);

    let nix = Nix::new(exec);

    let source = SystemSource::File {
        file: Path::new("/cache/system.nix"),
        dir: Path::new("/flake"),
    };

    let derivation = source.derivation(&nix).unwrap();
    dry_build(&nix, &derivation).unwrap();
    let values = source.values(&nix, &["a.b".into()]).unwrap();

    let calls = runner.calls();
    assert_eq!(calls[0].arg_after("--file"), Some("/cache/system.nix"));
    assert_eq!(calls[0].cwd.as_deref(), Some(Path::new("/flake")));
    assert!(calls[1].has_arg("/nix/store/x-system.drv^out"));
    assert_eq!(values["a.b"], 1_i32);
}
