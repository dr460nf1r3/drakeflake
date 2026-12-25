use drakeflake_config::{Config, Nix, Targets};
use drakeflake_open::{OpenOption, OpenRequest, Section};
use drakeflake_render::HostName;

use super::{Launch, Overrides, Startup, known, select_target};

fn saved() -> Nix {
    Nix {
        flake_path: "/saved".to_owned(),
        host: Some(HostName::from("saved-host")),
        kind: None,
        managed_path: Some("saved.nix".to_owned()),
    }
}

fn overrides(values: &[(&str, &str)]) -> Overrides {
    Overrides::from_lookup(|name| {
        values
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| (*value).to_owned())
    })
}

#[test]
fn blank_variables_are_ignored_alike() {
    let blank = overrides(&[
        ("DRAKEFLAKE_FLAKE", " "),
        ("DRAKEFLAKE_HOST", ""),
        ("DRAKEFLAKE_MANAGED_FILE", "\t"),
    ]);

    assert_eq!(blank, Overrides::default());
    assert_eq!(blank.apply(&saved()), saved());
}

#[test]
fn set_variables_win_over_the_saved_target() {
    let set = overrides(&[
        ("DRAKEFLAKE_FLAKE", "/env"),
        ("DRAKEFLAKE_HOST", "env-host"),
        ("DRAKEFLAKE_MANAGED_FILE", "env.nix"),
    ]);

    let nix = set.apply(&saved());

    assert_eq!(nix.flake_path, "/env");
    assert_eq!(nix.host, Some(HostName::from("env-host")));
    assert_eq!(nix.managed_path.as_deref(), Some("env.nix"));
}

#[test]
fn blank_saved_values_count_as_unset() {
    let nix = Overrides::default().apply(&Nix {
        flake_path: "/saved".to_owned(),
        host: Some(HostName::from(" ")),
        kind: None,
        managed_path: Some(String::new()),
    });

    assert_eq!(nix.host, None);
    assert_eq!(nix.managed_path, None);
}

#[test]
fn the_environment_picks_only_a_saved_target() {
    let mut targets = Targets::from(saved());
    targets.add("Servers", Nix::default()).unwrap();
    let mut config = Config {
        targets,
        ..Config::default()
    };

    let active = |current: &Config| current.targets.active().name.as_str().to_owned();

    assert_eq!(select_target(&mut config, Some(" ".to_owned())), None);
    assert_eq!(active(&config), "saved");

    assert_eq!(select_target(&mut config, Some("Servers".to_owned())), None);
    assert_eq!(active(&config), "Servers");

    let refused = select_target(&mut config, Some("Gone".to_owned())).unwrap();
    assert!(refused.contains("no target named \"Gone\""), "{refused}");
    assert_eq!(active(&config), "Servers");
}

#[test]
fn a_specialisation_alone_opens_something() {
    let startup = |specialisation: Option<&str>| Startup {
        config: Config::default(),
        overrides: Overrides::default(),
        launch: Launch::Load,
        opens: OpenRequest {
            specialisation: specialisation.map(ToOwned::to_owned),
            ..OpenRequest::default()
        },
        warning: None,
    };

    assert_eq!(startup(None).opens(), None);
    let normal = startup(Some("")).opens().unwrap();
    assert_eq!(normal.specialisation.as_deref(), Some(""));
}

#[test]
fn the_environment_opens_only_a_known_page() {
    let named = |name: &str| known("DRAKEFLAKE_SECTION", Some(name.to_owned()));

    assert_eq!(named(" inputs "), Some(Section::Inputs));
    assert_eq!(named("nowhere"), None);
    assert_eq!(named(" "), None);

    let option = |name: &str| known::<OpenOption>("DRAKEFLAKE_OPTION", Some(name.to_owned()));

    assert!(option("services.openssh.enable").is_some());
    assert_eq!(option("a\nb"), None);
}

#[test]
fn the_saved_kind_belongs_to_the_saved_host() {
    let kept = Nix {
        kind: Some("home".to_owned()),
        ..saved()
    };

    let kind = |values| overrides(values).apply(&kept).kind;

    assert_eq!(
        kind(&[("DRAKEFLAKE_MANAGED_FILE", "x.nix")]).as_deref(),
        Some("home")
    );
    assert_eq!(kind(&[("DRAKEFLAKE_HOST", "other")]), None);
    assert_eq!(kind(&[("DRAKEFLAKE_FLAKE", "/other")]), None);
}
