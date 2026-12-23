use super::*;
use crate::{Config, load_from, save_to};

const TWO: &str = "active = \"Servers\"\n\
    [[targets]]\nname = \"Personal\"\nflake_path = \"/home/user/nixos\"\nhost = \"alpha\"\n\
    [[targets]]\nname = \"Servers\"\nflake_path = \"/srv/infra\"\n";

fn parse(text: &str) -> Config {
    toml::from_str(text).unwrap()
}

fn nix(flake: &str) -> Nix {
    Nix {
        flake_path: flake.to_owned(),
        ..Nix::default()
    }
}

fn names(targets: &Targets) -> Vec<&str> {
    targets.iter().map(|target| target.name.as_str()).collect()
}

fn tray_names(targets: &Targets) -> Vec<Option<&str>> {
    targets
        .for_tray()
        .map(|(name, _)| name.map(TargetName::as_str))
        .collect()
}

#[test]
fn the_active_target_is_found_by_its_name() {
    let targets = parse(TWO).targets;

    assert_eq!(names(&targets), ["Personal", "Servers"]);
    assert_eq!(targets.active().nix.flake_path, "/srv/infra");
    assert_eq!(tray_names(&targets), [Some("Personal")]);
}

#[test]
fn an_old_nix_table_becomes_one_target_and_is_saved_as_such() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    std::fs::write(
        &path,
        "[nix]\nflake_path = \"/srv/infra\"\nhost = \"alpha\"\n",
    )
    .unwrap();

    let config = load_from(&path).unwrap();
    save_to(&config, &path).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();

    assert!(text.starts_with("active = \"infra\""), "{text}");
    assert!(
        text.contains("[[targets]]") && !text.contains("[nix]"),
        "{text}"
    );

    let again = load_from(&path).unwrap();
    assert_eq!(again, config);
    assert_eq!(again.targets.active().nix.host, Some("alpha".into()));
    assert_eq!(tray_names(&again.targets), [None]);
}

#[test]
fn saved_targets_win_over_an_old_nix_table() {
    let targets = parse(&format!("{TWO}\n[nix]\nflake_path = \"/old\"\n")).targets;

    assert_eq!(names(&targets), ["Personal", "Servers"]);
}

#[test]
fn an_unknown_active_name_loads_the_first_target() {
    let targets = parse(&TWO.replace("active = \"Servers\"", "active = \"Gone\"")).targets;

    assert_eq!(targets.active().name.as_str(), "Personal");
}

#[test]
fn two_targets_with_one_name_are_refused_by_name() {
    let error = toml::from_str::<Config>(&TWO.replace("Personal", "Servers")).unwrap_err();

    assert!(
        error.to_string().contains("two targets named \"Servers\""),
        "{error}"
    );
}

#[test]
fn a_new_target_needs_a_free_name() {
    let mut targets = parse(TWO).targets;

    assert_eq!(targets.free_name("/other/lab").as_str(), "lab");
    targets.add("lab", nix("/other/lab")).unwrap();
    assert_eq!(targets.free_name("/third/lab").as_str(), "lab 2");
    assert_eq!(
        targets.add(" Servers ", nix("/x")),
        Err(TargetsError::Taken("Servers".parse().unwrap()))
    );
    assert_eq!(
        targets.add("", nix("/x")),
        Err(TargetsError::Name(BadTargetName::Empty))
    );
}

#[test]
fn renaming_the_active_target_keeps_it_active() {
    let mut targets = parse(TWO).targets;

    targets.edit("Servers", "Infra", nix("/srv/new")).unwrap();

    assert_eq!(targets.active().name.as_str(), "Infra");
    assert_eq!(targets.active().nix.flake_path, "/srv/new");
    assert!(targets.edit("Infra", "Personal", nix("/srv/new")).is_err());
}

#[test]
fn only_a_target_that_is_not_loaded_is_removed() {
    let mut targets = parse(TWO).targets;

    assert_eq!(targets.remove("Servers"), Err(TargetsError::Active));
    assert_eq!(
        targets.remove("Personal").unwrap().nix.flake_path,
        "/home/user/nixos"
    );
    assert_eq!(names(&targets), ["Servers"]);
    assert_eq!(
        targets.select("Personal"),
        Err(TargetsError::Unknown("Personal".to_owned()))
    );
}

#[test]
fn moving_stops_at_both_ends() {
    let mut targets = parse(TWO).targets;

    targets.move_one("Personal", Direction::Up);
    targets.move_one("Servers", Direction::Down);
    assert_eq!(names(&targets), ["Personal", "Servers"]);

    targets.move_one("Servers", Direction::Up);
    assert_eq!(names(&targets), ["Servers", "Personal"]);
    targets.move_one("Servers", Direction::Down);
    assert_eq!(names(&targets), ["Personal", "Servers"]);
}

#[test]
fn the_first_setup_names_the_target_after_its_flake() {
    let mut targets = Targets::from(nix("/etc/nixos"));

    targets.set_active_nix(nix("/srv/infra"));
    assert_eq!(targets.active().name.as_str(), "infra");

    targets.edit("infra", "Mine", nix("/srv/infra")).unwrap();
    targets.set_active_nix(nix("/srv/lab"));
    assert_eq!(targets.active().name.as_str(), "Mine");
    assert_eq!(targets.active().nix.flake_path, "/srv/lab");
}
