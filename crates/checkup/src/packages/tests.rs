use super::*;
use crate::fix::fixed;

fn file(name: &str, text: &str) -> SourceFile {
    SourceFile {
        name: name.to_owned(),
        text: text.to_owned(),
    }
}

fn found(files: &[SourceFile]) -> Vec<Finding> {
    let used = [
        "/nix/store/x-source/a.nix".to_owned(),
        "/nix/store/x-source/b.nix".to_owned(),
        "/nix/store/x-source/generated.nix".to_owned(),
    ];

    package_findings(files, &used, |file| file.name == "generated.nix")
}

/// The text after the only fix of a file.
fn repaired(text: &str) -> String {
    let findings = found(&[file("a.nix", text)]);
    assert_eq!(findings.len(), 1, "{findings:?}");

    let (_runner, exec) = drakeflake_exec::testing::ScriptedRunner::answering(vec![]);
    let fix = findings.into_iter().next().unwrap().fix.unwrap();
    fixed(&exec, "a.nix", text, &[fix]).unwrap()
}

#[test]
fn a_package_twice_in_a_list_is_removed_once() {
    assert_eq!(
        repaired(
            "{ pkgs, ... }: {\n  environment.systemPackages = with pkgs; [\n    git\n    hello\n    git\n  ];\n}\n"
        ),
        "{ pkgs, ... }: {\n  environment.systemPackages = with pkgs; [\n    git\n    hello\n  ];\n}\n"
    );
}

#[test]
fn both_spellings_in_two_lists_of_a_file_are_the_same_package() {
    assert_eq!(
        repaired("{ pkgs, ... }: { home.packages = [ pkgs.git ] ++ (with pkgs; [ hello git ]); }"),
        "{ pkgs, ... }: { home.packages = [ pkgs.git ] ++ (with pkgs; [ hello ]); }"
    );
}

#[test]
fn a_list_under_a_condition_may_repeat_a_package() {
    let text = "{ pkgs, lib, ... }: {
      environment.systemPackages = [ pkgs.git ] ++ lib.optionals true [ pkgs.git ];
      home = lib.mkIf false { packages = [ pkgs.hello ]; };
      config.home.packages = [ pkgs.hello ];
    }";

    assert_eq!(found(&[file("a.nix", text)]), []);
}

#[test]
fn each_option_and_user_has_its_own_packages() {
    let text = "{ pkgs, ... }: {
      environment.systemPackages = [ pkgs.git ];
      users.users.alice.packages = [ pkgs.git ];
      users.users.bob = { packages = [ pkgs.git ]; };
    }";

    assert_eq!(found(&[file("a.nix", text)]), []);
}

#[test]
fn another_file_of_the_host_is_named_and_not_changed() {
    let text = "{ pkgs, ... }: { environment.systemPackages = [ pkgs.git ]; }";
    let findings = found(&[
        file("a.nix", text),
        file("generated.nix", text),
        file("unused.nix", text),
    ]);

    assert_eq!(findings.len(), 1);
    let finding = findings.first().unwrap();
    assert_eq!(finding.file, "a.nix");
    assert_eq!(finding.text, "git");
    assert_eq!(finding.fix, None);
    assert_eq!(
        finding.kind,
        Kind::RepeatedPackage {
            file: "generated.nix".to_owned(),
            line: 1
        }
    );
}
