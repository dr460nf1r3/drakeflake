use std::io::Write as _;
use std::path::Path;

use super::*;
use crate::load::{Read, load_with_notes};
use crate::theme::theme_name_from_kdeglobals;
use crate::tray::lock_held;

pub fn write_temp(content: &str) -> tempfile::NamedTempFile {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    file.write_all(content.as_bytes()).unwrap();
    file
}

#[test]
fn full_config() {
    let file = write_temp(
        "[general]\nhighlight_theme = \"Nord\"\n[nix]\nflake_path = \"/home/user/nixos\"\nhost = \"laptop\"\n",
    );

    let config = load_from(file.path()).unwrap();

    assert_eq!(config.targets.active().nix.flake_path, "/home/user/nixos");
    assert_eq!(config.targets.active().nix.host, Some("laptop".into()));
    assert_eq!(config.general.highlight_theme, "Nord");
}

#[test]
fn empty_file_uses_defaults() {
    let file = write_temp("");

    let config = load_from(file.path()).unwrap();

    assert_eq!(config.targets.active().nix.flake_path, default_flake_path());
    assert_eq!(config.targets.active().nix.host, None);
    assert_eq!(config.targets.active().nix.managed_path, None);
}

#[test]
fn partial_config_fills_defaults() {
    let file = write_temp("[nix]\nhost = \"server\"\n");

    let config = load_from(file.path()).unwrap();

    assert_eq!(config.targets.active().nix.flake_path, default_flake_path());
    assert_eq!(config.targets.active().nix.host, Some("server".into()));
}

#[test]
fn auto_commit_defaults_to_yes() {
    assert!(Config::default().general.auto_commit);

    let file = write_temp("[general]\nhighlight_theme = \"Nord\"\n");

    let config = load_from(file.path()).unwrap();

    assert!(config.general.auto_commit);
}

#[test]
fn auto_commit_can_be_switched_off() {
    let file = write_temp("[general]\nauto_commit = false\n");

    let config = load_from(file.path()).unwrap();

    assert!(!config.general.auto_commit);
}

#[test]
fn missing_file_errors() {
    let path = Path::new("/nonexistent-dir-xyz/config.toml");

    assert!(matches!(
        load_from(path),
        Err(ConfigError::Read { path: read, source }) if read == path && source.kind() == std::io::ErrorKind::NotFound
    ));
}

#[test]
fn desktop_theme_prefers_the_colour_scheme() {
    let look_only =
        "[General]\nColorSchemeHash=1e79\n[KDE]\nLookAndFeelPackage=Catppuccin-Mocha-Mauve\n";

    assert_eq!(
        theme_name_from_kdeglobals(look_only).as_deref(),
        Some("Catppuccin-Mocha-Mauve")
    );

    let both =
        "[KDE]\nLookAndFeelPackage=org.kde.breeze.desktop\n[General]\nColorScheme=BreezeDark\n";

    assert_eq!(
        theme_name_from_kdeglobals(both).as_deref(),
        Some("BreezeDark")
    );
    assert_eq!(theme_name_from_kdeglobals("[Icons]\nTheme=x\n"), None);
}

#[test]
fn roundtrip() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");

    let config = Config {
        general: General {
            highlight_theme: "Monokai".to_owned(),
            log_level: LevelFilter::Debug,
            blur: BlurMode::Off,
            auto_commit: false,
            show_terms: false,
        },
        targets: Targets::from(Nix {
            flake_path: "/home/user/nixos".to_owned(),
            host: Some("laptop".into()),
            kind: None,
            managed_path: Some("/home/user/nixos/modules/settings.nix".to_owned()),
        }),
        layout: LayoutConfig {
            mode: LayoutMode::Area,
            rules: LayoutConfig::parse_rules("services.openssh = ssh.nix").unwrap(),
        },
        tray: Tray {
            check_hours: 12,
            staged: false,
            ..Tray::default()
        },
        fleet: Fleet {
            status_minutes: 15,
            ..Fleet::default()
        },
        pull_requests: PullRequests {
            check: PullCheck::App,
            check_minutes: 90,
            github_login: true,
        },
        projects: Projects {
            folders: vec!["/home/user/tool".to_owned()],
        },
    };

    save_to(&config, &path).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(
        text.contains("[general]") && text.contains("[[targets]]"),
        "{text}"
    );
    let back = load_from(&path).unwrap();

    assert_eq!(back.targets.active().nix.flake_path, "/home/user/nixos");
    assert_eq!(back.general.highlight_theme, "Monokai");
    assert_eq!(back.general.blur, BlurMode::Off);
    assert_eq!(back.targets.active().nix.host, Some("laptop".into()));
    assert_eq!(
        back.targets.active().nix.managed_path.as_deref(),
        Some("/home/user/nixos/modules/settings.nix")
    );
    assert_eq!(back.layout, config.layout);
    assert_eq!(back.tray, config.tray);
    assert_eq!(back.fleet, config.fleet);
    assert_eq!(back.pull_requests, config.pull_requests);
    assert_eq!(back.projects, config.projects);
}

#[test]
fn blur_defaults_to_auto() {
    let file = write_temp("");

    let config = load_from(file.path()).unwrap();

    assert_eq!(config.general.blur, BlurMode::Auto);
}
#[test]
fn broken_toml_errors() {
    let file = write_temp("flake_path = [unclosed\n");

    assert!(matches!(
        load_from(file.path()),
        Err(ConfigError::Parse { path, source: _ }) if path == file.path()
    ));
}

#[test]
fn wrongly_typed_values_are_refused_not_defaulted() {
    for text in [
        "[tray]\ncheck_hours = \"six\"\n",
        "[tray]\nupdates = 1\n",
        "[general]\nblur = \"sometimes\"\n",
        "[nix]\nhost = 3\n",
    ] {
        let file = write_temp(text);
        let error = load_from(file.path()).unwrap_err();
        assert!(format!("{error:#}").contains("cannot parse"), "{text}");
    }
}

#[test]
fn saving_creates_missing_folders_and_reports_unwritable_ones() {
    let dir = tempfile::tempdir().unwrap();
    let nested = dir.path().join("a/b/config.toml");
    save_to(&Config::default(), &nested).unwrap();
    assert_eq!(
        load_from(&nested).unwrap().general.log_level,
        General::default().log_level
    );

    let blocker = dir.path().join("file");
    std::fs::write(&blocker, "").unwrap();
    let error = save_to(&Config::default(), &blocker.join("config.toml")).unwrap_err();
    assert!(format!("{error:#}").contains("cannot create"), "{error:#}");
}

#[test]
fn a_broken_file_is_never_overwritten() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    let broken = "[general\nflake_path = \"/mine\"\n";
    std::fs::write(&path, broken).unwrap();

    let error = save_to(&Config::default(), &path).unwrap_err();
    let message = format!("{error:#}");

    assert!(message.contains(&path.display().to_string()), "{message}");
    assert!(
        message.contains("cannot be parsed, so settings are not saved: "),
        "{message}"
    );
    assert!(!message.contains("Fix or remove"), "{message}");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), broken);
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn saving_creates_a_missing_file_and_replaces_a_valid_one() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    let mut config = Config::default();

    save_to(&config, &path).unwrap();
    assert!(path.exists());

    config.general.log_level = LevelFilter::Debug;
    save_to(&config, &path).unwrap();

    assert_eq!(
        load_from(&path).unwrap().general.log_level,
        LevelFilter::Debug
    );
    assert!(
        std::fs::read_to_string(&path)
            .unwrap()
            .contains("log_level = \"debug\""),
    );
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn blur_modes_are_saved_by_their_names() {
    for mode in [BlurMode::Auto, BlurMode::On, BlurMode::Off] {
        let config = Config {
            general: General {
                blur: mode,
                ..General::default()
            },
            ..Config::default()
        };

        let text = toml::to_string(&config).unwrap();

        assert!(
            text.contains(&format!("blur = \"{}\"", mode.as_str())),
            "{text}"
        );
        assert_eq!(mode.as_str().parse(), Ok(mode));
    }
}

#[test]
fn kdeglobals_ignores_empty_values_and_other_sections() {
    let text = "[General]\nColorScheme=\n[Colors:View]\nColorScheme=Wrong\n[KDE]\n  LookAndFeelPackage = org.kde.breezedark.desktop  \n";
    assert_eq!(
        theme_name_from_kdeglobals(text).as_deref(),
        Some("org.kde.breezedark.desktop")
    );
}

#[test]
fn a_bad_layout_rule_is_dropped_and_the_rest_of_the_config_loads() {
    let file = write_temp(
        "[general]\nauto_commit = false\n\n\
         [[layout.rules]]\nprefix = \"services\"\nfile = \"/etc/x.nix\"\n\n\
         [[layout.rules]]\nprefix = \"boot\"\nfile = \"boot.nix\"\n",
    );

    let Read {
        config,
        notes,
        outdated: _,
    } = load_with_notes(file.path()).unwrap();

    assert!(!config.general.auto_commit);
    assert_eq!(
        config
            .layout
            .rules
            .iter()
            .map(|rule| (rule.prefix(), rule.file()))
            .collect::<Vec<_>>(),
        [("boot", "boot.nix")]
    );
    assert_eq!(notes.len(), 1);
    assert!(notes[0].contains("(\"services\")"), "{notes:?}");
}

#[test]
fn layout_modes_round_trip_through_their_names() {
    let modes = [LayoutMode::Single, LayoutMode::Area, LayoutMode::AreaModule];
    assert_eq!(modes.map(|mode| mode.to_string().parse()), modes.map(Ok));
    assert_eq!(LayoutMode::AreaModule.to_string(), "area-module");
    assert_eq!("nope".parse::<LayoutMode>(), Err(UnknownLayoutMode));
    assert_eq!(UnknownLayoutMode.to_string(), "unknown layout mode");
}

#[test]
fn the_tray_probe_sees_an_exclusive_lock_and_leaves_it_free() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("drakeflake-tray.lock");
    let tray = std::fs::File::create(&path).unwrap();

    assert!(!lock_held(&path));
    tray.try_lock().unwrap();
    assert!(lock_held(&path));
}

#[test]
fn a_target_without_a_kind_is_still_read() {
    let read = |text: &str| toml::from_str::<Nix>(text).unwrap();

    assert_eq!(read("host = \"box\"").kind, None);
    assert_eq!(
        read("host = \"box\"\nkind = \"darwin\"").kind.as_deref(),
        Some("darwin")
    );
}
