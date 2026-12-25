use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;

/// What the nixpkgs of `tests/fixtures/testflake` answers.
const RECORDED: &str = include_str!("recorded.json");

fn target() -> Target {
    Target {
        flake: "github:owner/flake".to_owned(),
        host: "alpha".into(),
        ..Target::default()
    }
}

#[test]
fn the_recorded_answer_is_read() {
    let (runner, exec) = ScriptedRunner::answering(vec![Ok(success(RECORDED))]);
    let attrs = ["hello", "steam", "olm", "nope"].map(PackageAttr::from);
    let policy = package_policy(&Nix::new(exec), &target(), &attrs).unwrap();

    let verdict = |attr: &str| policy.packages[attr].clone();
    let steam = verdict("steam").unwrap();
    assert!(steam.unfree && !steam.insecure);
    assert_eq!(steam.pname, "steam");

    let olm = verdict("olm").unwrap();
    assert!(olm.insecure && olm.vulnerabilities[0].starts_with("The libolm"));
    assert_eq!(olm.name, "olm-3.2.16");
    assert_eq!(verdict("nope"), None);

    assert!(policy.list_merges && !policy.overridden);
    assert_eq!(policy.source, PkgsSource::default());
    assert_eq!(
        policy.defined_in.permitted_insecure_packages,
        ["/etc/nixos/extra.nix"]
    );

    let call = format!("{:?}", runner.calls()[0]);
    assert!(call.contains("specialArgs ? pkgs"), "{call}");
    assert!(!call.contains("__PKGS_SOURCE__"));
}

#[test]
fn attributes_reach_nix_as_text_only() {
    let (runner, exec) = ScriptedRunner::answering(vec![Ok(success(RECORDED))]);
    let attrs = [PackageAttr::from(r#"x" (throw "${y}")"#)];
    package_policy(&Nix::new(exec), &target(), &attrs).unwrap();

    let calls = runner.calls();
    let apply = calls[0].args.last().unwrap().to_string_lossy();
    assert!(
        apply.ends_with(r#""[\"x\\\" (throw \\\"\${y}\\\")\"]")"#),
        "{apply}"
    );
}
