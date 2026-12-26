use super::*;

const FLAKE: &str = "{
  outputs = { nixpkgs, ... }: {
    devShells.x86_64-linux =
      let
        pkgs = nixpkgs.legacyPackages.x86_64-linux;
      in
      {
        default = pkgs.mkShell {
          packages = [
            pkgs.cargo # builds
            pkgs.python3Packages.black
            (pkgs.git.override { withManual = false; })
          ];
        };
        docs = pkgs.mkShellNoCC { packages = with pkgs; [ mdbook ]; };
        computed = pkgs.mkShell { packages = builtins.attrValues { }; };
        bare = pkgs.mkShell { };
        other = pkgs.hello;
      };
  };
}
";

fn names(shell: &str) -> Vec<String> {
    shell_packages(FLAKE, shell)
        .unwrap()
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn packages_written_by_name_are_listed() {
    assert_eq!(names("default"), ["cargo", "python3Packages.black"]);
    assert_eq!(names("docs"), ["mdbook"]);
}

#[test]
fn a_package_is_added_the_way_the_list_is_written() {
    let long = add_to_shell(FLAKE, "default", &"hello".into()).unwrap();
    assert!(long.contains("\n            pkgs.hello\n"), "{long}");

    let short = add_to_shell(FLAKE, "docs", &"hello".into()).unwrap();
    assert!(short.contains("with pkgs; [ mdbook hello ]"), "{short}");
}

#[test]
fn adding_and_removing_gives_the_file_back() {
    for shell in ["default", "docs"] {
        let added = add_to_shell(FLAKE, shell, &"hello".into()).unwrap();
        assert_eq!(
            remove_from_shell(&added, shell, &"hello".into()).unwrap(),
            FLAKE
        );
    }
}

#[test]
fn a_removed_package_takes_its_comment_along() {
    let done = remove_from_shell(FLAKE, "default", &"cargo".into()).unwrap();
    assert!(
        !done.contains("cargo") && !done.contains("builds"),
        "{done}"
    );
}

#[test]
fn a_strange_name_is_quoted() {
    let done = add_to_shell(FLAKE, "docs", &"a.\"b; c\"".into()).unwrap();
    assert!(done.contains("a.\"b; c\""), "{done}");
}

#[test]
fn other_shapes_are_refused_with_a_reason() {
    let add = |text: &str, shell: &str, package: &str| {
        add_to_shell(text, shell, &package.into()).unwrap_err()
    };

    assert_eq!(add(FLAKE, "computed", "hello"), EditError::NoShellList);
    assert_eq!(add(FLAKE, "bare", "hello"), EditError::NoShellList);
    assert_eq!(add(FLAKE, "other", "hello"), EditError::NoShell);
    assert_eq!(add(FLAKE, "missing", "hello"), EditError::NoShell);
    assert_eq!(add(FLAKE, "default", "cargo"), EditError::PackageListed);
    assert_eq!(add("{ a = ", "default", "hello"), EditError::Syntax);

    let twice = "{ pkgs }: { a.default = pkgs.mkShell { }; b.default = pkgs.mkShell { }; }";
    assert_eq!(add(twice, "default", "hello"), EditError::SeveralShells);

    let without = "{ n }: { default = n.mkShell { packages = [ ]; }; }";
    assert_eq!(
        add(without, "default", "hello"),
        EditError::NotInScope(PKGS)
    );

    assert_eq!(
        remove_from_shell(FLAKE, "default", &"git".into()),
        Err(EditError::OtherForm)
    );
}

#[test]
fn a_name_of_the_file_is_no_package() {
    let text = "{ pkgs }: let own = 1; in { default = pkgs.mkShell { packages = with pkgs; [ own git ]; }; }";
    assert_eq!(
        shell_packages(text, "default").unwrap(),
        [PackageAttr::from("git")]
    );
}
