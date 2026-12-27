mod parts;

use std::collections::BTreeSet;

use drakeflake_hardware::Cpu;
use drakeflake_render::UserName;
use serde_json::json;

use super::*;
use crate::recipe::{Recipe, SYSTEM};
use crate::tests::{Fixture, choices, made, shipped};

const PROFILES: &str = "services.power-profiles-daemon.enable";

#[derive(Default)]
struct Setup {
    values: BTreeMap<OptionName, Value>,
    files: BTreeMap<OptionName, Vec<String>>,
    installed: HashSet<PackageAttr>,
    installed_home: Vec<String>,
    saved: ManagedState,
    plan: ManagedState,
    memory: Memory,
}

impl Setup {
    fn with(name: &str, value: Value) -> Self {
        Self {
            values: [(name.into(), value)].into(),
            ..Self::default()
        }
    }

    fn outcome(&self, recipe: &Recipe, choices: &Choices) -> Outcome {
        let fixture = Fixture::nixos().on(Some(Cpu::Amd), &["BAT0"]);
        let form = Form::new(recipe, &fixture.world(), choices);
        let config = Config {
            values: &self.values,
            files: &self.files,
            installed: &self.installed,
            installed_home: &self.installed_home,
            saved: &self.saved,
            plan: &self.plan,
        };

        Outcome::new(&form, choices, &config, &self.memory)
    }

    /// As the changes list does it once the user stages the recipe.
    fn stage(&mut self, recipe: &Recipe, choices: &Choices) {
        let outcome = self.outcome(recipe, choices);
        self.apply(outcome.bundle);
        self.memory.put(&recipe.id, Some(outcome.record));
    }

    fn remove(&mut self, recipe: &str) {
        let bundle = Outcome::removal(recipe, &self.plan, &self.memory);
        self.apply(bundle);
        self.memory.put(recipe, None);
    }

    fn apply(&mut self, bundle: Bundle) {
        for (name, option) in bundle.options {
            match option {
                Some(option) => self.plan.options.insert(name, option),
                None => self.plan.options.remove(&name),
            };
        }

        for PackageMove { attr, home, add } in bundle.packages {
            let packages = packages_of(&mut self.plan, home.as_ref());

            if add {
                packages.insert(attr);
            } else {
                packages.remove(&attr);
            }
        }
    }

    fn input(&self, name: &str) -> &str {
        self.plan
            .options
            .get(name)
            .map_or("", |option| option.input.as_str())
    }
}

fn docker() -> Recipe {
    made("[[group]]\nname = \"docker\"")
}

#[test]
fn a_new_setting_is_staged_with_its_type() {
    let outcome = Setup::default().outcome(shipped("steam"), &choices(&[]));

    assert_eq!(
        outcome.bundle.options,
        [(
            "programs.steam.enable".into(),
            Some(ManagedOption::typed("boolean", "true"))
        )]
    );
    assert_eq!(outcome.rows[0].state, RowState::Set);
    assert_eq!(outcome.rows[0].then, "true");
    assert!(outcome.record.has_staged());
}

#[test]
fn a_value_that_fits_leaves_nothing_to_do() {
    let setup = Setup::with("programs.steam.enable", json!(true));
    let outcome = setup.outcome(shipped("steam"), &choices(&[]));

    assert_eq!(outcome.rows[0].state, RowState::Fits);
    assert!(outcome.bundle.is_empty());
    assert!(!outcome.record.has_staged());
}

#[test]
fn a_staged_reset_does_not_count_as_set() {
    let mut setup = Setup::with("programs.steam.enable", json!(true));
    let option = ManagedOption::typed("boolean", "true");
    setup
        .saved
        .options
        .insert("programs.steam.enable".into(), option);

    let outcome = setup.outcome(shipped("steam"), &choices(&[]));
    assert_eq!(outcome.rows[0].state, RowState::Set);
}

#[test]
fn a_kept_value_stays() {
    let mut setup = Setup::with("programs.steam.enable", json!(false));
    setup
        .files
        .insert("programs.steam.enable".into(), vec!["games.nix".to_owned()]);

    let row = &setup.outcome(shipped("steam"), &choices(&[])).rows[0];
    assert!(row.keepable);
    assert_eq!(
        (&*row.now, row.files.as_slice()),
        ("false", &["games.nix".to_owned()][..])
    );

    let keep = Choices {
        kept: ["programs.steam.enable".into()].into(),
        ..choices(&[])
    };

    let outcome = setup.outcome(shipped("steam"), &keep);

    assert_eq!(outcome.rows[0].state, RowState::Kept);
    assert!(outcome.bundle.is_empty());
    assert!(outcome.record.settings.is_empty());
}

#[test]
fn a_key_of_a_set_is_compared_by_itself() {
    let mut setup = Setup::with(
        "services.tlp.settings",
        json!({ "START_CHARGE_THRESH_BAT0": 75_i32 }),
    );

    setup
        .values
        .insert("services.tlp.enable".into(), json!(true));

    let answers = choices(&[("tool", "tlp"), ("limit", "yes")]);

    let outcome = setup.outcome(shipped("battery"), &answers);
    let states: BTreeMap<&str, RowState> = outcome
        .rows
        .iter()
        .map(|row| (row.name.as_str(), row.state))
        .collect();

    assert_eq!(
        states["services.tlp.settings.START_CHARGE_THRESH_BAT0"],
        RowState::Fits
    );
    assert_eq!(
        states["services.tlp.settings.STOP_CHARGE_THRESH_BAT0"],
        RowState::Set
    );
}

#[test]
fn a_staged_value_is_not_set_yet() {
    let mut setup = Setup::default();
    setup.stage(shipped("battery"), &choices(&[]));

    let state = |of: &Setup| of.outcome(shipped("battery"), &choices(&[])).rows[0].state;

    assert_eq!(state(&setup), RowState::Staged);

    setup.saved = setup.plan.clone();
    assert_eq!(state(&setup), RowState::Fits);
}

#[test]
fn a_rival_is_turned_off_only_on_request() {
    let setup = Setup::with(PROFILES, json!(true));
    let tlp = choices(&[("tool", "tlp")]);

    let asked = setup.outcome(shipped("battery"), &tlp).conflicts;
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].option, PROFILES);
    assert!(!asked[0].off);

    let off = Choices {
        off: [PROFILES.into()].into(),
        ..tlp
    };

    let outcome = setup.outcome(shipped("battery"), &off);

    assert!(outcome.conflicts[0].off);
    assert!(outcome.bundle.options.contains(&(
        PROFILES.into(),
        Some(ManagedOption::typed("boolean", "false"))
    )));
}

#[test]
fn a_staged_rival_is_a_conflict_too() {
    let mut setup = Setup::default();
    setup.stage(shipped("battery"), &choices(&[]));
    assert_eq!(setup.input(PROFILES), "true");

    let recipe = made("[[set]]\noptions = [\"services.tlp.enable\"]\ninput = \"true\"");
    assert_eq!(setup.outcome(&recipe, &choices(&[])).conflicts.len(), 1);
}

#[test]
fn another_answer_takes_the_old_settings_out() {
    let mut setup = Setup::default();
    setup.stage(
        shipped("battery"),
        &choices(&[("tool", "tlp"), ("limit", "yes")]),
    );
    assert_eq!(setup.plan.options.len(), 3);

    setup.stage(
        shipped("battery"),
        &choices(&[("tool", "tlp"), ("limit", "no")]),
    );
    assert_eq!(setup.plan.options.len(), 1);
    assert_eq!(setup.input("services.tlp.enable"), "true");
}

#[test]
fn lists_are_joined_and_split_again() {
    let groups = "users.users.alice.extraGroups";
    let mut setup = Setup::with(groups, json!(["wheel"]));
    setup.plan.options.insert(
        groups.into(),
        ManagedOption::typed("list of string", "video"),
    );
    setup.saved = setup.plan.clone();

    setup.stage(&docker(), &choices(&[]));
    assert_eq!(setup.input(groups), "video\ndocker");

    setup.remove("made");
    assert_eq!(setup.input(groups), "video");
}

#[test]
fn a_group_from_another_file_is_not_repeated() {
    let setup = Setup::with("users.users.alice.extraGroups", json!(["docker"]));

    assert!(setup.outcome(&docker(), &choices(&[])).bundle.is_empty());
}

#[test]
fn an_installed_package_is_known_by_its_version() {
    let setup = Setup::with(
        "programs.steam.extraCompatPackages",
        json!([{ "_drakeflakeDrv": "proton-ge-bin-GE-Proton9-1" }]),
    );

    let outcome = setup.outcome(shipped("steam"), &choices(&[("proton-ge", "yes")]));
    assert_eq!(outcome.rows[1].state, RowState::Fits);
}

#[test]
fn a_list_in_an_expression_takes_no_item() {
    let mut setup = Setup::default();
    let option = ManagedOption {
        mode: InputMode::Expression,
        ..ManagedOption::typed("list of string", "lib.mkForce [ ]")
    };

    setup
        .plan
        .options
        .insert("users.users.alice.extraGroups".into(), option);

    let outcome = setup.outcome(&docker(), &choices(&[]));

    assert_eq!(outcome.rows[0].state, RowState::Expression);
    assert!(outcome.bundle.is_empty());
}

#[test]
fn removing_leaves_what_was_changed_since() {
    let mut setup = Setup::default();
    setup.stage(shipped("steam"), &choices(&[("transfer", "yes")]));
    setup.plan.options.insert(
        "programs.steam.enable".into(),
        ManagedOption::typed("boolean", "false"),
    );

    setup.remove("steam");
    assert_eq!(setup.input("programs.steam.enable"), "false");
    assert_eq!(setup.plan.options.len(), 1);
}

#[test]
fn removing_leaves_what_another_recipe_uses() {
    let mut setup = Setup::default();
    let other = Recipe {
        id: "other".to_owned(),
        ..made("[[set]]\noptions = [\"xdg.portal.enable\"]\ninput = \"true\"")
    };

    setup.stage(shipped("flathub"), &choices(&[("who", SYSTEM)]));
    setup.stage(&other, &choices(&[]));

    setup.remove("flathub");
    assert_eq!(setup.plan.options.len(), 1);
    assert_eq!(setup.input("xdg.portal.enable"), "true");

    setup.remove("other");
    assert!(setup.plan.is_empty());
}

#[test]
fn a_package_of_a_home_is_added_and_removed() {
    let mut setup = Setup::default();
    let home = choices(&[("who", "home")]);

    setup.stage(shipped("flathub"), &home);
    assert!(setup.plan.home_packages[&UserName::from("alice")].contains("flatpak"));
    assert_eq!(
        setup.outcome(shipped("flathub"), &home).rows[1].state,
        RowState::Staged
    );

    setup.remove("flathub");
    assert!(setup.plan.home_packages.values().all(BTreeSet::is_empty));

    setup.installed_home = vec!["flatpak".to_owned()];
    assert_eq!(
        setup.outcome(shipped("flathub"), &home).rows[1].state,
        RowState::Fits
    );
}

#[test]
fn the_priority_of_the_user_stays() {
    let mut setup = Setup::default();
    setup.stage(shipped("steam"), &choices(&[]));
    let name = OptionName::from("programs.steam.enable");
    let option = setup.plan.options.get_mut(&name).unwrap();
    option.host = Some("box".into());

    assert!(
        setup
            .outcome(shipped("steam"), &choices(&[]))
            .bundle
            .is_empty()
    );
}
