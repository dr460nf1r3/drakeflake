use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;

#[test]
fn only_plain_attribute_names_are_spliced_as_package_sets() {
    for name in [
        "python3Packages",
        "haskellPackages",
        "kdePackages",
        "_x",
        "a-b",
    ] {
        assert!(is_package_set_name(name), "{name}");
    }

    for name in ["", "a.b", "a b", "x\"", "${x}", "pkgs; builtins.exec", "ä"] {
        assert!(!is_package_set_name(name), "{name}");
    }
}

#[test]
fn a_bad_set_name_is_refused_before_anything_is_evaluated() {
    let target = Target {
        flake: "/etc/nixos".to_owned(),
        host: "box".into(),
        ..Target::default()
    };

    let refused = package_set_index(
        &Nix::system(),
        &target,
        "x or (import ./evil.nix)",
        &mut Skips::new(Vec::new(), &|_, _| {
            panic!("nothing may be evaluated");
        }),
    );

    assert!(matches!(
        refused,
        Err(FlakeError::NotPackageSet(set)) if set == "x or (import ./evil.nix)"
    ));
}

#[test]
fn package_sets_are_the_marked_attributes_sorted() {
    let merged: Map<String, Value> = serde_json::from_str(
        r#"{ "xorg": true, "hello": false, "aspellDicts": true, "broken": null, "lib": "yes" }"#,
    )
    .unwrap();

    assert_eq!(set_names(&merged), ["aspellDicts", "xorg"]);
}

#[test]
fn one_walk_returns_the_packages_and_the_sets() {
    let answer = r#"{ "hello": { "d": "A greeting", "v": "2.12" }, "xorg": true, "lib": null }"#;
    let (_runner, exec) = ScriptedRunner::start(|_| Ok(success(answer)));
    let target = Target {
        flake: "github:owner/flake".to_owned(),
        host: "box".into(),
        ..Target::default()
    };

    let packages = package_index(&Nix::new(exec), &target, &mut Skips::quiet(Vec::new())).unwrap();

    assert_eq!(packages.index, r#"{"hello":{"d":"A greeting","v":"2.12"}}"#);
    assert_eq!(packages.sets, ["xorg"]);
}

#[test]
fn the_reasons_for_a_build_are_asked_for_all_packages_at_once() {
    let answer =
        r#"{ "/nix/store/a-hello.drv": "overlay", "/nix/store/b-terraform.drv": "unfree" }"#;

    let (runner, exec) = ScriptedRunner::answering(vec![Ok(success(answer))]);

    let target = Target {
        flake: "github:owner/flake".to_owned(),
        host: "alpha".into(),
        ..Target::default()
    };

    let wanted = BTreeMap::from([
        ("/nix/store/a-hello.drv".to_owned(), "hello".to_owned()),
        ("/nix/store/c-${x}.drv".to_owned(), "${x}".to_owned()),
    ]);

    let causes = build_causes(&Nix::new(exec), &target, &wanted).unwrap();

    assert_eq!(causes["/nix/store/a-hello.drv"], BuildCause::Overlay);
    assert_eq!(causes["/nix/store/b-terraform.drv"], BuildCause::Unfree);
    assert!(
        format!("{:?}", runner.calls()[0]).contains(r"\\${x}"),
        "a name reaches Nix unescaped: {:?}",
        runner.calls()[0]
    );
}

#[test]
fn names_of_a_foreign_list_reach_nix_as_text_only() {
    let (runner, exec) = ScriptedRunner::answering(vec![Ok(success(r#"["kdePackages.kate"]"#))]);

    let target = Target {
        flake: "github:owner/flake".to_owned(),
        host: "box".into(),
        ..Target::default()
    };

    let attrs = ["kdePackages.kate", r#"x" (builtins.exec "${y}")"#].map(PackageAttr::from);
    let known = known_packages(&Nix::new(exec), &target, &attrs).unwrap();

    assert_eq!(known, [PackageAttr::from("kdePackages.kate")]);

    let calls = runner.calls();

    let apply = calls
        .iter()
        .flat_map(|call| &call.args)
        .filter_map(|arg| arg.to_str())
        .find(|arg| arg.contains("fromJSON"))
        .unwrap();

    assert!(
        apply.ends_with(r#""[\"kdePackages.kate\",\"x\\\" (builtins.exec \\\"\${y}\\\")\"]")"#),
        "{apply}"
    );
}
