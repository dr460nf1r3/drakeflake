//! What a recipe can hold beyond plain settings.

use super::*;

const DATA: &str = "[[set]]\noptions = [\"users.users.{user}.home\"]\ninput = \"{home}/data\"";

#[test]
fn a_setting_of_a_user_needs_one() {
    let recipe = made(DATA);
    let mut fixture = Fixture::nixos();

    fixture
        .values
        .insert("users.users.alice.home".into(), "/srv/alice".into());

    let form = fixture.form(&recipe, &[]);
    assert_eq!(settings(&form)["users.users.alice.home"], "/srv/alice/data");
    assert_eq!(
        reads(&recipe, &fixture.world()),
        [OptionName::from("users.users.alice.home")]
    );

    fixture.users.push("bob".into());
    let of_two = fixture.form(&recipe, &[]);
    assert!(of_two.lacks_user());
    assert_eq!(of_two.settings.len(), 0);
}

#[test]
fn a_typed_answer_goes_into_the_settings() {
    let recipe = made(
        "[[question]]\nid = \"name\"\nkind = \"text\"\ntext = \"\"\ncheck = \"word\"\n[[set]]\noptions = [\"services.tlp.settings.NAME\"]\ninput = \"{answer.name}\"",
    );

    let empty = Fixture::nixos().form(&recipe, &[]);
    assert_eq!(asked(&empty, "name").problem, Some(Problem::Empty));
    assert!(!empty.is_answered());
    assert_eq!(empty.settings.len(), 0);

    let wrong = Fixture::nixos().form(&recipe, &[("name", "a b")]);
    assert_eq!(answer_of(&wrong, "name"), "a b");
    assert_eq!(wrong.settings.len(), 0);

    let form = Fixture::nixos().form(&recipe, &[("name", " box ")]);
    assert!(form.is_answered());

    // The type of the option takes a Nix literal.
    assert_eq!(settings(&form)["services.tlp.settings.NAME"], "\"box\"");
}

#[test]
fn a_secret_of_sops_is_an_expression() {
    let recipe = made(
        "[[question]]\nid = \"key\"\nkind = \"secret\"\ntext = \"\"\n[[set]]\noptions = [\"users.users.{user}.home\"]\ninput = \"{answer.key}\"",
    );

    let mut fixture = Fixture::nixos();
    fixture.secrets = vec!["key".to_owned()];

    let form = fixture.form(&recipe, &[("key", "sops:key")]);
    assert_eq!(asked(&form, "key").choices[0].value, "sops:key");
    assert_eq!(form.settings[0].mode, InputMode::Expression);
    assert_eq!(form.settings[0].input, "config.sops.secrets.key.path");

    let path = fixture.form(&recipe, &[("key", "/var/lib/key")]);
    assert_eq!(path.settings[0].mode, InputMode::Typed);
    assert_eq!(path.settings[0].input, "/var/lib/key");
}

#[test]
fn settings_of_one_list_are_joined() {
    let recipe = made(
        "[[set]]\noptions = [\"programs.steam.extraCompatPackages\"]\ninput = \"proton-ge-bin\"\n[[set]]\noptions = [\"programs.steam.extraCompatPackages\"]\ninput = \"steam-tinker proton-ge-bin\"",
    );

    let form = Fixture::nixos().form(&recipe, &[]);
    assert_eq!(form.settings.len(), 1);
    assert_eq!(form.settings[0].input, "proton-ge-bin steam-tinker");
}

#[test]
fn the_configuration_suggests_an_answer() {
    let mut fixture = Fixture::nixos();
    let containers = shipped("containers");
    assert_eq!(
        answer_of(&fixture.form(containers, &[]), "engine"),
        "podman"
    );

    fixture
        .values
        .insert("virtualisation.docker.enable".into(), true.into());

    let form = fixture.form(containers, &[]);
    assert_eq!(answer_of(&form, "engine"), "docker");
    assert!(asked(&form, "engine").detected);
    assert!(reads(containers, &fixture.world()).contains(&"virtualisation.docker.enable".into()));
}

#[test]
fn a_setting_can_depend_on_an_option() {
    let mut fixture = Fixture::nixos();
    fixture
        .values
        .insert("boot.loader.grub.enable".into(), true.into());

    let form = fixture.form(shipped("free-space"), &[("entries", "5")]);
    let names = settings(&form);

    assert!(names.contains_key("boot.loader.grub.configurationLimit"));
    assert!(!names.contains_key("boot.loader.systemd-boot.configurationLimit"));
}

#[test]
fn a_flake_is_only_needed_without_its_options() {
    let recipe = |option: &str| {
        made(&format!(
            "[[input]]\nid = \"musnix\"\nflake = \"github:musnix/musnix\"\nmodule = \"musnix\"\n[[set]]\noptions = [\"{option}\"]\ninput = \"true\"\nfrom = \"musnix\""
        ))
    };

    let gone = recipe("elsewhere.enable");
    let form = Fixture::nixos().form(&gone, &[]);
    assert_eq!(form.off, None);
    assert_eq!(form.inputs[0].id, "musnix");

    let known = recipe("services.tlp.enable");
    assert_eq!(Fixture::nixos().form(&known, &[]).inputs.len(), 0);
}

#[test]
fn hardware_that_is_missing_turns_a_recipe_off() {
    let nvidia = shipped("nvidia");
    let amd = Fixture::nixos().on(None, &[]);

    assert_eq!(
        amd.form(nvidia, &[]).off,
        Some(Missing::Hardware(Need::NvidiaGraphics))
    );
    assert_eq!(Fixture::nixos().form(nvidia, &[]).off, None);

    let card = amd.with_graphics(&[(0x10de, 1)]);
    assert_eq!(card.form(nvidia, &[]).off, None);
}

#[test]
fn a_new_group_counts_at_the_next_login() {
    let docker = Fixture::nixos().form(shipped("containers"), &[("engine", "docker")]);
    assert_eq!(docker.effect, Some(Effect::Login));

    let podman = Fixture::nixos().form(shipped("containers"), &[]);
    assert_eq!(podman.effect, None);
}

#[test]
fn a_type_of_free_keys_goes_as_deep_as_needed() {
    let known = Fixture::nixos()
        .world()
        .known("made.free.a.b.c", false)
        .unwrap();

    assert_eq!(known.read, "made.free");
    assert_eq!(known.type_name, crate::world::UNKNOWN_TYPE);

    let deep = Fixture::nixos()
        .world()
        .known("made.deep.a.b", false)
        .unwrap();

    assert_eq!(deep.type_name, "boolean");

    let either = Fixture::nixos()
        .world()
        .known("made.either.a.b", false)
        .unwrap();

    assert_eq!(either.type_name, "string or boolean");

    let values = [(
        "made.free".into(),
        serde_json::json!({ "a": { "b": 1_i32 } }),
    )]
    .into();

    let two = Fixture::nixos()
        .world()
        .known("made.free.a.b", false)
        .unwrap();

    assert_eq!(two.value(&values), Some(&1_i32.into()));
}
