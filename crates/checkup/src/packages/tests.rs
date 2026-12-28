use super::*;
use crate::fix::fixed;

const SYSTEM: &str = "environment.systemPackages";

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

    package_findings(files, SYSTEM, &used, |file| file.name == "generated.nix")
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
fn a_package_is_found_twice_in_every_form_of_a_list() {
    for (before, after) in [
        (
            "[ pkgs.git ] ++ lib.mkBefore [ pkgs.git pkgs.vim ]",
            "[ pkgs.git ] ++ lib.mkBefore [ pkgs.vim ]",
        ),
        (
            "lib.mkMerge [ (lib.mkAfter [ pkgs.git ]) (lib.mkOrder 10 (with pkgs; [ git ])) ]",
            "lib.mkMerge [ (lib.mkAfter [ pkgs.git ]) (lib.mkOrder 10 (with pkgs; [ ])) ]",
        ),
        (
            "lib.mkDefault [ pkgs.git pkgs.git ]",
            "lib.mkDefault [ pkgs.git ]",
        ),
        (
            "lib.mkForce ([ pkgs.git ] ++ [ pkgs.git ])",
            "lib.mkForce ([ pkgs.git ] ++ [ ])",
        ),
        (
            "lib.mkOverride 40 [ pkgs.git pkgs.git ]",
            "lib.mkOverride 40 [ pkgs.git ]",
        ),
        (
            "lib.mkIf x [ pkgs.git pkgs.git ]",
            "lib.mkIf x [ pkgs.git ]",
        ),
        (
            "[ ] ++ lib.optionals x [ pkgs.git pkgs.git ]",
            "[ ] ++ lib.optionals x [ pkgs.git ]",
        ),
        (
            "if x then [ pkgs.git pkgs.git ] else [ ]",
            "if x then [ pkgs.git ] else [ ]",
        ),
        (
            "let x = 1; in [ pkgs.git pkgs.git ]",
            "let x = 1; in [ pkgs.git ]",
        ),
        ("[ pkgs.git pkgs.\"git\" ]", "[ pkgs.git ]"),
    ] {
        let text = |value: &str| {
            format!("{{ lib, pkgs, ... }}: {{\n  environment.systemPackages = {value};\n}}\n")
        };

        assert_eq!(repaired(&text(before)), text(after));
    }
}

#[test]
fn a_package_twice_for_a_user_is_removed_once() {
    for option in [
        "home.packages",
        "users.users.alice.packages",
        "home-manager.users.alice.home.packages",
    ] {
        let text = |list: &str| {
            format!(
                "{{ pkgs, ... }}: {{\n  {option} = with pkgs; [\n    git # vcs\n{list}  ];\n}}\n"
            )
        };

        assert_eq!(repaired(&text("    vim\n    git\n")), text("    vim\n"));
    }

    let module = |list: &str| {
        format!(
            "{{ ... }}: {{ home-manager.users.alice = {{ pkgs, ... }}: {{ home.packages = [ {list} ]; }}; }}"
        )
    };

    assert_eq!(repaired(&module("pkgs.git pkgs.git")), module("pkgs.git"));
}

#[test]
fn a_set_that_replaces_another_one_may_repeat_a_package() {
    let set = "{ environment.systemPackages = [ pkgs.git ]; }";
    let text = format!("{{ pkgs, ... }}: {set} // {set}");

    assert_eq!(found(&[file("a.nix", &text)]), []);
}

#[test]
fn a_list_under_a_condition_may_repeat_a_package() {
    let text = "{ pkgs, lib, ... }: {
      environment.systemPackages = [ pkgs.git ] ++ lib.optionals true [ pkgs.git ];
      users.users.bob.packages = lib.mkMerge [
        (lib.mkIf a [ pkgs.git ])
        (lib.mkIf b [ pkgs.git ])
        (if c then [ pkgs.git ] else [ pkgs.git ])
      ];
      home = lib.mkIf false { packages = [ pkgs.hello ]; };
      config.home.packages = [ pkgs.hello ];
    }";

    assert_eq!(found(&[file("a.nix", text)]), []);
}

#[test]
fn each_option_and_user_has_its_own_packages() {
    let text = "{ pkgs, ... }: {
      environment.systemPackages = [ pkgs.git ];
      home-manager.users.alice.home.packages = [ pkgs.git ];
      home-manager.users.bob = { pkgs, ... }: { home.packages = [ pkgs.git ]; };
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

#[test]
fn a_package_twice_in_a_file_has_a_fix_also_when_another_file_lists_it() {
    let list = |names: &str| {
        format!("{{ pkgs, ... }}: {{ environment.systemPackages = with pkgs; [ {names} ]; }}")
    };

    let findings = found(&[file("a.nix", &list("jq")), file("b.nix", &list("jq jq"))]);
    let fixable: Vec<bool> = findings.iter().map(|found| found.fix.is_some()).collect();

    assert_eq!(fixable, [false, true], "{findings:?}");
}

#[test]
fn only_the_entry_goes_whatever_stands_around_it() {
    for (before, after) in [
        // A comment ends the line before.
        ("git\n  # c\n  git vim\n", "git\n  # c\n  vim\n"),
        ("git\n  # c\n  git\n  vim\n", "git\n  # c\n  vim\n"),
        ("git\n  # c\n  git ", "git\n  # c\n  "),
        ("git\n  # c\ngit", "git\n  # c\n"),
        ("git # c\n  git # d\n  vim\n", "git # c\n  # d\n  vim\n"),
        ("git # c\n\n  git\n\n  vim\n", "git # c\n\n\n  vim\n"),
        // Block comments.
        ("git /* c */ git vim ", "git /* c */ vim "),
        ("git /* c\n  */git vim ", "git /* c\n  */ vim "),
        ("git\n  /* c */ git /* d */\n", "git\n  /* c */ /* d */\n"),
        ("git git/* d */ vim ", "git/* d */ vim "),
        // Several on a line.
        ("git git ", "git "),
        ("git vim\n  hello git\n", "git vim\n  hello\n"),
        ("git\n  git hello vim\n", "git\n  hello vim\n"),
        // Windows line breaks and spaces at the end.
        ("git\r\n  git  \r\n  vim\r\n", "git\r\n  vim\r\n"),
    ] {
        let file = |entries: &str| {
            format!("{{ pkgs, ... }}: {{ home.packages = with pkgs; [ {entries}]; }}")
        };

        assert_eq!(repaired(&file(before)), file(after));
    }
}

#[test]
fn a_bare_name_below_another_with_is_not_compared() {
    for scope in ["unstable", "pkgs.kdePackages", "lib"] {
        let text = format!(
            "{{ pkgs, unstable, ... }}: {{ home.packages = with pkgs; [ vlc ] ++ (with {scope}; [ vlc ]); }}"
        );

        assert_eq!(found(&[file("a.nix", &text)]), [], "{scope}");
    }

    assert_eq!(
        repaired(
            "{ pkgs, lib, ... }: { home.packages = with lib; [ pkgs.vlc ] ++ (with pkgs; [ vlc ]); }"
        ),
        "{ pkgs, lib, ... }: { home.packages = with lib; [ pkgs.vlc ] ++ (with pkgs; [ ]); }"
    );
}

#[test]
fn a_home_repeats_a_package_across_its_files() {
    let text = "{ pkgs, ... }: { home.packages = [ pkgs.git ]; }";
    let files = [file("a.nix", text), file("b.nix", text)];
    let used = ["/nix/store/x-source/a.nix", "/nix/store/x-source/b.nix"].map(str::to_owned);
    let count = |option| package_findings(&files, option, &used, |_| false).len();

    assert_eq!(count("home.packages"), 1);
    assert_eq!(count(SYSTEM), 0);
}

#[test]
fn a_file_with_the_same_name_in_another_folder_is_not_used() {
    let text = "{ pkgs, ... }: { environment.systemPackages = [ pkgs.git ]; }";

    assert_eq!(
        package_findings(
            &[
                file("packages.nix", text),
                file("hosts/beta/packages.nix", text)
            ],
            SYSTEM,
            &["/nix/store/x-source/hosts/beta/packages.nix".to_owned()],
            |_| false,
        ),
        []
    );
}

#[test]
fn a_name_the_file_binds_itself_is_no_package_of_nixpkgs() {
    let lists = "home.packages = [ pkgs.git ] ++ (with pkgs; [ git git.lib ])";
    let twice = "home.packages = with pkgs; [ git ] ++ [ pkgs.git ]";

    let texts = [
        format!("{{ pkgs, ... }}: let git = custom; in {{ {lists}; }}"),
        format!("{{ pkgs, ... }}: let inherit (custom) git; in {{ {lists}; }}"),
        format!("{{ pkgs, ... }}: let git.lib = 1; in {{ {lists}; }}"),
        format!("{{ pkgs, git, ... }}: {{ {lists}; }}"),
        format!("{{ pkgs, ... }}@git: {{ {lists}; }}"),
        format!("{{ pkgs, ... }}: git: {{ {lists}; }}"),
        format!("{{ pkgs, ... }}: rec {{ git = custom; {lists}; }}"),
        format!("{{ pkgs, ... }}: rec {{ inherit (custom) git; {lists}; }}"),
        // `pkgs` is another one.
        format!("{{ pkgs, ... }}: let pkgs = custom; in {{ {twice}; }}"),
        format!("{{ pkgs, ... }}: let inherit (custom) pkgs; in {{ {twice}; }}"),
        format!("pkgs: {{ {twice}; }}"),
        format!("{{ pkgs, ... }}: rec {{ pkgs = custom; {twice}; }}"),
        format!("let pkgs = custom; in {{ {twice}; }}"),
        format!("{{ {twice}; }}"),
    ];

    let compared: Vec<&String> = texts
        .iter()
        .filter(|text| !found(&[file("a.nix", text)]).is_empty())
        .collect();

    assert_eq!(compared, Vec::<&String>::new());
}

#[test]
fn a_binding_of_another_name_hides_no_package() {
    for (before, after) in [
        ("let vim = custom; in {", "}"),
        ("let x = { git = custom; }; in {", "}"),
        ("{ git = custom;", "}"),
        ("{ x = git: git;", "}"),
    ] {
        let text = |list: &str| {
            format!("{{ pkgs, ... }}: {before} home.packages = with pkgs; [ {list} ]; {after}")
        };

        assert_eq!(repaired(&text("git hello git")), text("git hello"));
    }
}

#[test]
fn two_modules_in_a_file_have_their_own_packages() {
    let module = "{ pkgs, ... }: { environment.systemPackages = [ pkgs.git ]; }";
    let text = format!("[ ({module}) ({module}) ]");

    assert_eq!(found(&[file("a.nix", &text)]), []);
}
