use super::*;

const SYSTEM: &str = "environment.systemPackages";

fn module(value: &str) -> String {
    format!("{{ lib, pkgs, ... }}:\n{{\n  environment.systemPackages = {value};\n}}\n")
}

fn add(value: &str, package: &str) -> Result<String, EditError> {
    add_package(&module(value), &SYSTEM.into(), &package.into())
}

fn remove(value: &str, package: &str) -> Result<Removed, EditError> {
    remove_package(&module(value), &SYSTEM.into(), &package.into())
}

#[test]
fn a_new_package_is_written_like_its_neighbours() {
    for (value, wanted) in [
        ("[ ]", "[ pkgs.git ]"),
        ("[\n  ]", "[ pkgs.git ]"),
        ("[ pkgs.vim ]", "[ pkgs.vim pkgs.git ]"),
        ("with pkgs; [ vim ]", "with pkgs; [ vim git ]"),
        ("with pkgs; [ ]", "with pkgs; [ git ]"),
        (
            "with pkgs; [ pkgs.vim ]",
            "with pkgs; [ pkgs.vim pkgs.git ]",
        ),
        ("with lib; [ pkgs.vim ]", "with lib; [ pkgs.vim pkgs.git ]"),
        (
            "with pkgs; [\n    vim # editor\n    curl\n  ]",
            "with pkgs; [\n    vim # editor\n    curl\n    git\n  ]",
        ),
        (
            "with pkgs; [\n    vim /* editor */\n  ]",
            "with pkgs; [\n    vim /* editor */\n    git\n  ]",
        ),
        (
            "[ pkgs.vim\n    pkgs.curl ]",
            "[ pkgs.vim\n    pkgs.curl\n    pkgs.git ]",
        ),
        (
            "[\n    # nothing yet\n  ]",
            "[\n    # nothing yet\n    pkgs.git\n  ]",
        ),
    ] {
        assert_eq!(add(value, "git").unwrap(), module(wanted), "{value}");
    }
}

#[test]
fn a_sorted_list_stays_sorted() {
    let list = "with pkgs; [\n    curl # http\n    # editors\n    Vim\n  ]";

    for (package, wanted) in [
        (
            "bat",
            "with pkgs; [\n    bat\n    curl # http\n    # editors\n    Vim\n  ]",
        ),
        (
            "git",
            "with pkgs; [\n    curl # http\n    git\n    # editors\n    Vim\n  ]",
        ),
        (
            "zsh",
            "with pkgs; [\n    curl # http\n    # editors\n    Vim\n    zsh\n  ]",
        ),
    ] {
        assert_eq!(add(list, package).unwrap(), module(wanted), "{package}");
    }

    assert_eq!(
        add("[ pkgs.b pkgs.c ]", "a").unwrap(),
        module("[ pkgs.a pkgs.b pkgs.c ]")
    );

    assert_eq!(
        add("[ pkgs.b pkgs.d (pkgs.x.override { }) ]", "c").unwrap(),
        module("[ pkgs.b pkgs.d (pkgs.x.override { }) pkgs.c ]")
    );
}

#[test]
fn the_first_list_without_a_condition_takes_the_package() {
    assert_eq!(
        add(
            "lib.optionals x [ pkgs.a ] ++ lib.mkBefore (with pkgs; [ b ]) ++ [ pkgs.c ]",
            "kdePackages.kate"
        )
        .unwrap(),
        module(
            "lib.optionals x [ pkgs.a ] ++ lib.mkBefore (with pkgs; [ b kdePackages.kate ]) ++ [ pkgs.c ]"
        )
    );

    for value in [
        "lib.mkIf x [ pkgs.a ]",
        "import ./list.nix",
        "if x then [ ] else [ ]",
    ] {
        assert_eq!(add(value, "git"), Err(EditError::NoList), "{value}");
    }

    assert_eq!(
        add("[ pkgs.a ] ++ [ pkgs.git ]", "git"),
        Err(EditError::PackageListed)
    );
}

#[test]
fn a_file_without_a_list_gets_one() {
    let adding = |text: &str| add_package(text, &SYSTEM.into(), &"_7zz".into());

    assert_eq!(
        adding("{ ... }:\n{\n  services.a.enable = true;\n}\n").unwrap(),
        "{ pkgs, ... }:\n{\n  services.a.enable = true;\n  environment.systemPackages = [ pkgs._7zz ];\n}\n"
    );

    assert_eq!(
        adding("{ ... }: let pkgs = import ./old.nix; in { a = 1; }"),
        Err(EditError::Hidden("pkgs".to_owned()))
    );
    assert_eq!(adding("[ ]"), Err(EditError::Shape));
}

#[test]
fn a_bare_name_that_the_file_binds_is_not_used() {
    let text = "{ pkgs, git, ... }: { environment.systemPackages = with pkgs; [ vim ]; }";

    assert_eq!(
        add_package(text, &SYSTEM.into(), &"git".into()).unwrap(),
        text.replace("vim", "vim pkgs.git")
    );
}

#[test]
fn a_package_leaves_with_its_line_and_comment() {
    for (value, wanted) in [
        ("[ pkgs.git ]", "[ ]"),
        ("[ pkgs.git pkgs.vim ]", "[ pkgs.vim ]"),
        ("with pkgs; [ vim git ]", "with pkgs; [ vim ]"),
        ("with pkgs; [ pkgs.git ]", "with pkgs; [ ]"),
        ("lib.mkForce [ pkgs.\"git\" ]", "lib.mkForce [ ]"),
        ("[ pkgs.vim ] ++ [ pkgs.git ]", "[ pkgs.vim ] ++ [ ]"),
        (
            "with pkgs; [\n    # tools\n    git # vcs\n    vim # editor\n  ]",
            "with pkgs; [\n    # tools\n    vim # editor\n  ]",
        ),
        (
            "with pkgs; [\n    git vim # both\n  ]",
            "with pkgs; [\n    vim # both\n  ]",
        ),
    ] {
        assert_eq!(
            remove(value, "git").unwrap(),
            Removed {
                text: module(wanted),
                conditional: false
            },
            "{value}"
        );
    }
}

#[test]
fn a_package_under_a_condition_is_removed_and_told() {
    for value in [
        "[ pkgs.vim ] ++ lib.optionals x [ pkgs.git ]",
        "lib.mkIf x [ pkgs.git ]",
        "lib.mkMerge [ [ ] (lib.mkIf x (with pkgs; [ git ])) ]",
    ] {
        assert!(remove(value, "git").unwrap().conditional, "{value}");
    }

    let around = "{ lib, pkgs, ... }: lib.mkIf x { environment.systemPackages = [ pkgs.git ]; }";
    assert!(
        remove_package(around, &SYSTEM.into(), &"git".into())
            .unwrap()
            .conditional
    );
}

#[test]
fn an_unclear_package_is_refused() {
    for value in [
        "[ (pkgs.git.override { }) ]",
        "[ git ]",
        "with pkgs; with old; [ git ]",
        "lib.optional x pkgs.git",
        "[ pkgs.gitFull ]",
        "[ (pkgs.git or null) ]",
    ] {
        assert_eq!(remove(value, "git"), Err(EditError::OtherForm), "{value}");
    }

    for value in [
        "[ pkgs.git pkgs.git ]",
        "[ pkgs.git ] ++ (with pkgs; [ git ])",
    ] {
        assert_eq!(
            remove(value, "git"),
            Err(EditError::PackageTwice),
            "{value}"
        );
    }

    for (value, name) in [
        ("let pkgs = old; in [ pkgs.git ]", "pkgs"),
        ("let pkgs = old; in with pkgs; [ git ]", "pkgs"),
        ("let git = old; in with pkgs; [ git ]", "git"),
    ] {
        assert_eq!(
            remove(value, "git"),
            Err(EditError::Hidden(name.to_owned())),
            "{value}"
        );
    }

    assert_eq!(
        remove_package(
            "rec { pkgs = old; environment.systemPackages = [ pkgs.git ]; }",
            &SYSTEM.into(),
            &"git".into()
        ),
        Err(EditError::Hidden("pkgs".to_owned()))
    );

    assert_eq!(
        add("let pkgs = old; in [ ]", "git"),
        Err(EditError::Hidden("pkgs".to_owned()))
    );
}

#[test]
fn the_packages_of_a_user_are_found_below_the_user() {
    let text = "{ pkgs, ... }: { users.users.alice = { packages = [ pkgs.git ]; }; }";

    assert_eq!(
        remove_package(text, &"users.users.alice.packages".into(), &"git".into())
            .unwrap()
            .text,
        text.replace("[ pkgs.git ]", "[ ]")
    );
}

#[test]
fn a_module_inside_of_another_one_has_the_same_packages() {
    let inner =
        "{ pkgs, ... }: { home-manager.users.bob = { pkgs, ... }: { home.packages = [ ]; }; }";

    let option = "home-manager.users.bob.home.packages".into();

    assert_eq!(
        add_package(inner, &option, &"git".into()).unwrap(),
        inner.replace("[ ]", "[ pkgs.git ]")
    );

    assert_eq!(
        add_package(
            "{ ... }: { users.users.bob = { config, ... }: { packages = [ ]; }; }",
            &"users.users.bob.packages".into(),
            &"git".into()
        ),
        Err(EditError::NotInScope("pkgs"))
    );
}
