use drakeflake_config::Nix;
use drakeflake_render::HostName;

use super::Overrides;

fn saved() -> Nix {
    Nix {
        flake_path: "/saved".to_owned(),
        host: Some(HostName::from("saved-host")),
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
        managed_path: Some(String::new()),
    });

    assert_eq!(nix.host, None);
    assert_eq!(nix.managed_path, None);
}
