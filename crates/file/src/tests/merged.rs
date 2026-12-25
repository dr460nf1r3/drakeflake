use std::path::Path;

use drakeflake_config::{LayoutConfig, LayoutMode};
use drakeflake_exec::Context;
use drakeflake_plan::WritePlan;
use drakeflake_state::{InputMode, ManagedState, Priority};

use super::{option, require_nix_instantiate, sample};
use crate::layout::PACKAGES_PATH;
use crate::*;

fn with_package_option(mut state: ManagedState) -> ManagedState {
    let mut listed = option("list of package", "pkgs.hello");
    listed.priority = Some(Priority::Merge);
    state.options.insert(PACKAGES_PATH.into(), listed);
    state
}

fn plan(state: &ManagedState, layout: &LayoutConfig, entry: &str) -> WritePlan {
    let entry = Path::new(entry);
    let folder = settings_folder(entry);
    let rendered = state.render_layout(layout, folder.as_deref()).unwrap();
    write_plan(entry, rendered, None, None).unwrap()
}

fn layout(mode: LayoutMode, rules: &str) -> LayoutConfig {
    LayoutConfig {
        mode,
        rules: LayoutConfig::parse_rules(rules).unwrap(),
    }
}

#[test]
fn the_package_option_and_added_packages_share_a_file() {
    require_nix_instantiate();

    let base = with_package_option(sample());
    let gaming = ManagedState {
        specialisations: [("gaming".parse().unwrap(), base.clone())].into(),
        ..ManagedState::default()
    };

    for (name, state, layout) in [
        ("single file", &base, layout(LayoutMode::Single, "")),
        (
            "a rule",
            &base,
            layout(
                LayoutMode::AreaModule,
                "environment.systemPackages = apps.nix",
            ),
        ),
        (
            "a specialisation",
            &gaming,
            layout(LayoutMode::AreaModule, ""),
        ),
    ] {
        let plan = plan(state, &layout, "/f/drakeflake.nix");
        let both = plan
            .write
            .values()
            .find(|text| text.contains("pkgs.hello"))
            .unwrap();

        assert!(both.contains("pkgs.vim"), "{name}: {both}");
        assert_eq!(both.matches("lib.mkMerge").count(), 1, "{name}: {both}");

        for text in plan.write.values() {
            check_syntax(&Context::system(), text)
                .unwrap_or_else(|error| panic!("{name}: {error}\n{text}"));
        }
    }
}

#[test]
fn an_option_below_a_whole_set_is_still_valid_nix() {
    require_nix_instantiate();

    let mut state = ManagedState::default();
    let mut users = option("attribute set of (submodule)", "lib.mkForce { }");
    users.mode = InputMode::Expression;
    state.options.insert("users.users".into(), users);
    state.options.insert(
        "users.users.alpha.uid".into(),
        option("signed integer", "1"),
    );

    check_syntax(&Context::system(), &state.render().unwrap()).unwrap();
}

/// The entry of an output folder is `default.nix` itself.
#[test]
fn a_rule_for_the_folder_entry_keeps_its_settings() {
    for rule in ["a = default.nix", "a = ./default"] {
        let layout = layout(LayoutMode::AreaModule, rule);
        let plan = plan(&sample(), &layout, "/f/default.nix");
        let entry = plan.write.get(Path::new("/f/default.nix")).unwrap();

        assert!(entry.contains("a.opt = "), "{entry}");
        assert!(!entry.contains("./default.nix"), "{entry}");
    }

    let layout = layout(LayoutMode::AreaModule, "a = default.nix");
    let plan = plan(&sample(), &layout, "/f/drakeflake.nix");
    let part = plan
        .write
        .get(Path::new("/f/drakeflake/default.nix"))
        .unwrap();

    assert!(part.contains("a.opt = "), "{part}");
}
