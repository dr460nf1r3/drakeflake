mod parts;

use drakeflake_hardware::Cpu;
use drakeflake_render::OptionName;

use super::*;
use crate::recipe::Need;
use crate::tests::{Fixture, choices, made, settings, shipped};

fn answer_of<'a>(form: &'a Form<'_>, id: &str) -> &'a str {
    &asked(form, id).answer
}

fn asked<'a, 'b>(form: &'a Form<'b>, id: &str) -> &'a Asked<'b> {
    form.questions
        .iter()
        .find(|asked| asked.question.id == id)
        .unwrap()
}

fn missing(form: &Form<'_>, id: &str, value: &str) -> Option<Missing> {
    asked(form, id)
        .choices
        .iter()
        .find(|choice| choice.value == value)
        .unwrap()
        .missing
        .clone()
}

#[test]
fn the_answers_choose_the_settings() {
    let fixture = Fixture::nixos();
    let steam = shipped("steam");

    let plain = settings(&fixture.form(steam, &[]));
    assert_eq!(plain.len(), 1);
    assert_eq!(plain["programs.steam.enable"], "true");

    let more = settings(&fixture.form(steam, &[("remote-play", "yes"), ("proton-ge", "yes")]));
    assert_eq!(more.len(), 3);
    assert_eq!(more["programs.steam.extraCompatPackages"], "proton-ge-bin");
}

#[test]
fn a_missing_option_takes_only_its_answer() {
    let fixture = Fixture::without("programs.steam.remotePlay.openFirewall");
    let form = fixture.form(shipped("steam"), &[("remote-play", "yes")]);

    assert_eq!(form.off, None);
    assert_eq!(answer_of(&form, "remote-play"), "no");
    assert_eq!(
        missing(&form, "remote-play", "yes"),
        Some(Missing::Option(
            "programs.steam.remotePlay.openFirewall".to_owned()
        ))
    );
    assert_eq!(settings(&form).len(), 1);
}

#[test]
fn without_a_needed_option_the_recipe_is_off() {
    let fixture = Fixture::without("programs.steam.enable");
    let form = fixture.form(shipped("steam"), &[]);

    assert_eq!(
        form.off,
        Some(Missing::Option("programs.steam.enable".to_owned()))
    );
}

#[test]
fn a_missing_default_gives_way_to_the_next_answer() {
    let fixture = Fixture::without("services.power-profiles-daemon.enable");
    let form = fixture.form(shipped("battery"), &[]);

    assert_eq!(answer_of(&form, "tool"), "tlp");
}

#[test]
fn a_renamed_option_is_found_by_its_old_name() {
    let recipe = made(
        "[[set]]\noptions = [\"services.gone.enable\", \"services.tlp.enable\"]\ninput = \"true\"",
    );

    let form = Fixture::nixos().form(&recipe, &[]);

    assert_eq!(form.off, None);
    assert!(settings(&form).contains_key("services.tlp.enable"));
}

#[test]
fn every_battery_gets_its_limits() {
    let laptop = Fixture::nixos().on(Some(Cpu::Intel), &["BAT0", "BAT1"]);
    let answers = [("tool", "tlp"), ("limit", "yes")];
    let form = laptop.form(shipped("battery"), &answers);
    let limits = settings(&form);

    assert_eq!(
        limits["services.tlp.settings.START_CHARGE_THRESH_BAT0"],
        "75"
    );
    assert_eq!(
        limits["services.tlp.settings.STOP_CHARGE_THRESH_BAT1"],
        "80"
    );

    let asus = Fixture::nixos().on(None, &["BATT"]);
    let renamed = settings(&asus.form(shipped("battery"), &answers));
    assert!(renamed.contains_key("services.tlp.settings.STOP_CHARGE_THRESH_BAT0"));
}

#[test]
fn without_a_known_battery_there_is_no_limit() {
    let tlp = [("tool", "tlp"), ("limit", "yes")];
    let battery = shipped("battery");

    let other_host = Fixture::nixos().form(battery, &tlp);
    assert_eq!(
        missing(&other_host, "limit", "yes"),
        Some(Missing::Unknown(Need::Battery))
    );

    let desktop = Fixture::nixos().on(Some(Cpu::Amd), &[]).form(battery, &tlp);
    assert_eq!(
        missing(&desktop, "limit", "yes"),
        Some(Missing::Hardware(Need::Battery))
    );
    assert_eq!(settings(&desktop).len(), 1);
}

#[test]
fn the_processor_suggests_an_answer() {
    let battery = shipped("battery");

    let intel = Fixture::nixos()
        .on(Some(Cpu::Intel), &[])
        .form(battery, &[]);

    assert!(asked(&intel, "thermald").detected);

    assert_eq!(answer_of(&intel, "thermald"), "yes");

    let amd = Fixture::nixos().on(Some(Cpu::Amd), &[]).form(battery, &[]);
    assert_eq!(
        missing(&amd, "thermald", "yes"),
        Some(Missing::Hardware(Need::Intel))
    );

    let unknown = Fixture::nixos().form(battery, &[]);
    assert_eq!(answer_of(&unknown, "thermald"), "no");
    assert_eq!(missing(&unknown, "thermald", "yes"), None);
}

#[test]
fn a_home_is_offered_when_there_is_one() {
    let flathub = shipped("flathub");
    let nixos = Fixture::nixos();

    assert_eq!(answer_of(&nixos.form(flathub, &[]), "who"), "system");

    let home = nixos.form(flathub, &[("who", "home")]);
    assert!(settings(&home).contains_key("home-manager.users.alice.xdg.systemDirs.data"));
    assert_eq!(home.packages[0].home, Some("alice".into()));

    let mut nobody = Fixture::nixos();
    nobody.users.clear();
    let form = nobody.form(flathub, &[("who", "home")]);
    assert!(
        form.questions
            .iter()
            .all(|asked| asked.question.id != "who")
    );
    assert!(settings(&form).contains_key("services.flatpak.enable"));
}

#[test]
fn a_standalone_home_gets_only_the_home_settings() {
    let form = Fixture::home().form(shipped("flathub"), &[]);

    assert_eq!(form.questions.len(), 0);
    assert_eq!(form.packages[0].home, None);
    assert_eq!(
        settings(&form).into_keys().collect::<Vec<_>>(),
        ["xdg.systemDirs.data"]
    );
}

#[test]
fn the_tools_of_a_group_are_rivals() {
    let form = Fixture::nixos().form(shipped("battery"), &[("tool", "tlp")]);
    let rivals: Vec<&str> = form
        .rivals
        .iter()
        .map(|rival| rival.known.option.as_str())
        .collect();

    assert!(rivals.contains(&"services.power-profiles-daemon.enable"));
    assert!(!rivals.contains(&"services.tlp.enable"));
    assert_eq!(Fixture::nixos().form(shipped("steam"), &[]).rivals.len(), 0);
}

#[test]
fn an_excluded_option_is_a_rival_without_a_group() {
    let recipe = made(
        "[[set]]\noptions = [\"services.thermald.enable\"]\ninput = \"true\"\n[[exclude]]\noption = \"services.watt.enable\"",
    );

    let form = Fixture::nixos().form(&recipe, &[]);

    assert_eq!(form.rivals.len(), 1);
    assert_eq!(form.rivals[0].title, "");
}

#[test]
fn a_group_needs_a_user() {
    let recipe = made("[[group]]\nname = \"docker\"\nroot = true\n[[group]]\nname = \"libvirtd\"");
    let one = Fixture::nixos().form(&recipe, &[]);

    assert_eq!(one.groups, [("docker", true), ("libvirtd", false)]);
    assert_eq!(
        settings(&one)["users.users.alice.extraGroups"],
        "docker\nlibvirtd"
    );

    let mut two = Fixture::nixos();
    two.users.push("bob".into());
    assert!(two.form(&recipe, &[]).lacks_user());

    let bob = Choices {
        user: Some("bob".into()),
        ..choices(&[])
    };

    let form = Form::new(&recipe, &two.world(), &bob);

    assert!(!form.lacks_user());
    assert!(settings(&form).contains_key("users.users.bob.extraGroups"));
}

#[test]
fn everything_an_answer_could_need_is_read() {
    let names = reads(shipped("battery"), &Fixture::nixos().world());
    let names: Vec<&str> = names.iter().map(OptionName::as_str).collect();

    assert!(names.contains(&"services.tlp.settings"));
    assert!(names.contains(&"services.tuned.enable"));
    assert!(!names.iter().any(|name| name.contains("THRESH")));
}

#[test]
fn a_key_that_the_type_does_not_take_is_unknown() {
    let world = Fixture::nixos();

    assert!(
        world
            .world()
            .known("services.tlp.settings.ANY", false)
            .is_some()
    );
    assert!(
        world
            .world()
            .known("services.tlp.settings.a.b", false)
            .is_none()
    );
    assert!(
        world
            .world()
            .known("services.tlp.enable.x", false)
            .is_none()
    );
    assert!(world.world().known("services.gone", false).is_none());
}
