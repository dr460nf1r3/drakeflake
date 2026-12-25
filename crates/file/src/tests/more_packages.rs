use drakeflake_config::{LayoutConfig, LayoutMode};
use drakeflake_exec::Context;
use drakeflake_state::{EVERY_UNFREE, ManagedState, UNFREE_LIST};

use super::require_nix_instantiate;
use crate::*;

fn with_users() -> ManagedState {
    let mut state = ManagedState::default();
    state.packages.insert("git".into());
    state
        .home_packages
        .insert("alice".into(), ["jq".into(), "vim".into()].into());
    state
        .user_packages
        .insert("bob.b".into(), ["vim".into()].into());
    state.allowed_unfree.insert("steam".to_owned());
    state.permitted_insecure.insert("olm-3.2.16".to_owned());
    state
}

#[test]
fn users_get_their_own_lists() {
    let mut state = with_users();
    let gaming = "gaming".parse().unwrap();
    let mut inner = ManagedState::default();
    inner
        .home_packages
        .insert("alice".into(), ["mangohud".into()].into());
    state.specialisations.insert(gaming, inner);

    let text = state.render().unwrap();

    for line in [
        "environment.systemPackages = [ pkgs.git ];",
        "home-manager.users.alice.home.packages = [ pkgs.jq pkgs.vim ];",
        "users.users.\"bob.b\".packages = [ pkgs.vim ];",
        "specialisation.gaming.configuration.home-manager.users.alice.home.packages = [ pkgs.mangohud ];",
    ] {
        assert!(text.contains(line), "{line} is missing in {text}");
    }

    require_nix_instantiate();
    check_syntax(&Context::system(), &text).unwrap();
    assert_eq!(ManagedState::parse(&text).unwrap(), Some(state));
}

#[test]
fn exceptions_are_plain_values_below_nixpkgs_config() {
    let mut state = with_users();
    let text = state.render().unwrap();
    assert!(
        text.contains("allowUnfreePredicate = pkg: builtins.elem (lib.getName pkg) [ \"steam\" ];")
    );
    assert!(text.contains("permittedInsecurePackages = [ \"olm-3.2.16\" ];"));
    assert!(!text.contains("mkOverride"), "{text}");

    state.allowed_unfree.insert(UNFREE_LIST.to_owned());
    state.allowed_unfree.insert(EVERY_UNFREE.to_owned());
    let listed = state.render().unwrap();
    assert!(listed.contains("allowUnfreePackages = [ \"steam\" ];"));
    assert!(listed.contains("allowUnfree = true;"));
    assert!(!listed.contains("allowUnfreePredicate"));

    require_nix_instantiate();
    check_syntax(&Context::system(), &listed).unwrap();
}

#[test]
fn a_name_from_nixpkgs_stays_a_string() {
    let mut state = ManagedState::default();
    state
        .permitted_insecure
        .insert("x\" ]; evil = \"${y}".to_owned());

    let text = state.render().unwrap();
    assert!(text.contains(r#"[ "x\" ]; evil = \"\${y}" ]"#), "{text}");
}

#[test]
fn a_layout_puts_the_packages_of_a_user_into_their_folder() {
    let layout = LayoutConfig {
        mode: LayoutMode::Area,
        rules: Vec::new(),
    };

    let rendered = with_users()
        .render_layout(&layout, Some("drakeflake"))
        .unwrap();

    let files: Vec<String> = rendered
        .parts
        .iter()
        .map(|part| part.path.display().to_string())
        .collect();

    assert_eq!(
        files,
        [
            "drakeflake/home-manager/alice/home.nix",
            "drakeflake/nixpkgs.nix",
            "drakeflake/packages.nix",
            "drakeflake/users.nix",
        ]
    );
}
