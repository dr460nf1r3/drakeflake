use super::*;

fn module(settings: &str) -> String {
    format!("{{ config, lib, pkgs, ... }}: {{ {settings} }}")
}

fn names(text: &str) -> Vec<(String, String)> {
    listed_packages(text)
        .into_iter()
        .map(|listed| (listed.option.to_string(), listed.package.to_string()))
        .collect()
}

/// Whether the second of two entries repeats the first, in one file and in two.
fn repeats(text: &str) -> (bool, bool) {
    let listed = listed_packages(text);

    let [first, second] = listed.as_slice() else {
        panic!("not two entries: {listed:?}")
    };

    (second.repeats(first), second.repeats_across_files(first))
}

#[test]
fn the_lists_of_the_system_and_of_each_user_are_read() {
    let text = module(
        "config.environment.systemPackages = lib.mkBefore [ pkgs.a ];
        users.users.\"bob.b\" = { packages = with pkgs; [ kdePackages.kate ]; };
        home-manager.users.alice = { pkgs, ... }: { home.packages = [ pkgs.c ]; };
        home.packages = [ pkgs.d (pkgs.e.override { }) ];
        fonts.packages = [ pkgs.f ];",
    );

    let wanted = [
        ("environment.systemPackages", "a"),
        ("users.users.\"bob.b\".packages", "kdePackages.kate"),
        ("home-manager.users.alice.home.packages", "c"),
        ("home.packages", "d"),
    ]
    .map(|(option, package)| (option.to_owned(), package.to_owned()));

    assert_eq!(names(&text), wanted);

    let first = listed_packages(&text).remove(0);
    assert_eq!(text.get(first.range), Some("pkgs.a"));
}

#[test]
fn a_name_with_another_meaning_is_left_out() {
    for text in [
        "{ pkgs, ... }: let pkgs = old; in { home.packages = [ pkgs.git ]; }",
        "{ pkgs, git, ... }: { home.packages = with pkgs; [ git ]; }",
        "pkgs: { home.packages = [ pkgs.git ]; }",
        "{ home.packages = [ pkgs.git ]; }",
    ] {
        assert_eq!(names(text), [], "{text}");
    }
}

#[test]
fn entries_repeat_in_one_list_or_when_both_lists_always_count() {
    for (settings, wanted) in [
        ("home.packages = [ pkgs.a pkgs.a ];", (true, true)),
        (
            "home.packages = [ pkgs.a ] ++ lib.mkAfter [ pkgs.a ];",
            (true, true),
        ),
        (
            "home.packages = lib.mkIf x [ pkgs.a pkgs.a ];",
            (true, false),
        ),
        (
            "home.packages = lib.optionals x [ pkgs.a ] ++ [ pkgs.a ];",
            (false, false),
        ),
        ("home = f { packages = [ pkgs.a pkgs.a ]; };", (true, false)),
        ("home.packages = [ pkgs.a pkgs.b ];", (false, false)),
        (
            "home.packages = [ pkgs.a ]; environment.systemPackages = [ pkgs.a ];",
            (false, false),
        ),
    ] {
        assert_eq!(repeats(&module(settings)), wanted, "{settings}");
    }
}

#[test]
fn a_list_with_another_priority_takes_the_place_of_the_first() {
    for (first, second, wanted) in [
        ("lib.mkForce", "lib.mkBefore", false),
        ("lib.mkForce", "lib.mkDefault", false),
        ("lib.mkOverride 40", "lib.mkOverride 60", false),
        ("lib.mkForce", "mkForce", true),
        ("lib.mkOverride 40", "lib.mkOverride 40", true),
    ] {
        let lists = format!("lib.mkMerge [ ({first} [ pkgs.a ]) ({second} [ pkgs.a ]) ]");
        let text = module(&format!("home.packages = {lists};"));
        assert_eq!(repeats(&text), (wanted, wanted), "{lists}");
    }

    let around = "{ pkgs, ... }: lib.mkMerge [
      { home.packages = [ pkgs.a ]; }
      { home = lib.mkForce { packages = [ pkgs.a ]; }; }
    ]";

    assert_eq!(repeats(around), (false, false));
}

#[test]
fn the_pkgs_of_two_functions_are_not_the_same() {
    let text = "{ pkgs, ... }: with pkgs; {
      home-manager.users.bob = { pkgs, ... }: { home.packages = lib.mkMerge [ [ git ] [ pkgs.git ] ]; };
    }";

    assert!(!repeats(text).0);

    let curried = "{ pkgs, ... }: { pkgs }: { home.packages = [ pkgs.a ] ++ [ pkgs.a ]; }";
    assert!(repeats(curried).0);
}
