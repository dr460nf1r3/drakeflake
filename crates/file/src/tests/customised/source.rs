use drakeflake_state::{SourceChange, SourceRef, Upstream};

use super::*;

fn newer(at: SourceRef) -> SourceChange {
    SourceChange {
        version: "0.16".parse().unwrap(),
        from: Upstream::Github {
            repo: "Alexays/Waybar".parse().unwrap(),
            at,
        },
        hash: format!("sha256-{}=", "a".repeat(43)).parse().unwrap(),
    }
}

#[test]
fn another_version_is_written_out_in_full() {
    let custom = Customisation {
        source: Some(newer(SourceRef::Tag("v0.16".parse().unwrap()))),
        dropped_patches: ["${x}.patch".to_owned()].into(),
        patches: vec![patch("fix.patch", "-a\n+b\n")],
        ..with(&[("withX", Argument::Switch(true))])
    };

    let text = customised("pkgs.waybar", &custom, PatchText::Empty, "").unwrap();
    let expected = format!(
        r#"(pkgs.waybar.override {{
  withX = true;
}}).overrideAttrs (old: {{
  version = "0.16";
  src = pkgs.fetchFromGitHub {{
    owner = "Alexays";
    repo = "Waybar";
    tag = "v0.16";
    hash = "sha256-{}=";
  }};
  patches = (builtins.filter (patch: !(builtins.elem (patch.name or (baseNameOf (toString patch))) [ "\${{x}}.patch" ])) (old.patches or [ ])) ++ [
    (pkgs.writeText "fix.patch" "")
  ];
}})"#,
        "a".repeat(43)
    );

    assert_eq!(text, expected);
    require_nix_instantiate();
    drakeflake_validate::parse_expression(&text).unwrap();
}

#[test]
fn a_commit_is_named_as_the_revision() {
    let commit = SourceRef::Commit("b".repeat(40).parse().unwrap());
    let custom = Customisation {
        source: Some(newer(commit)),
        ..Customisation::default()
    };

    let text = customised("pkgs.waybar", &custom, PatchText::Empty, "").unwrap();
    assert!(
        text.contains(&format!("rev = \"{}\";", "b".repeat(40))),
        "{text}"
    );
    assert!(!text.contains("patches"), "{text}");
}

#[test]
fn a_patch_is_dropped_without_another_version() {
    let dropped = Customisation {
        dropped_patches: ["old.patch".to_owned()].into(),
        ..Customisation::default()
    };

    let text = customised("pkgs.waybar", &dropped, PatchText::Empty, "").unwrap();
    assert!(
        text.contains("[ \"old.patch\" ])) (old.patches or [ ]));"),
        "{text}"
    );
}

#[test]
fn a_home_of_its_own_installs_the_customised_package() {
    let custom = Customisation {
        source: Some(newer(SourceRef::Tag("v0.16".parse().unwrap()))),
        ..Customisation::default()
    };

    let single = LayoutConfig {
        mode: LayoutMode::Single,
        rules: Vec::new(),
    };

    let state = state("waybar", custom);
    let text = state
        .render_module(&single, None, ModuleKind::Home)
        .unwrap()
        .entry;

    assert!(
        text.contains("home.packages = [ (lib.hiPrio customised.waybar) ];"),
        "{text}"
    );
    assert!(!text.contains("overlays"), "{text}");
    assert_eq!(ManagedState::parse(&text).unwrap(), Some(state));

    require_nix_instantiate();
    check_syntax(&Context::system(), &text).unwrap();
}
