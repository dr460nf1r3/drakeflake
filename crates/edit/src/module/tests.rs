use super::*;

const TEXT: &str = "{ programs.git.enable = false; }";
const SHORT: &str = "programs.git.enable";
const OF_BOB: &str = "home-manager.users.bob.programs.git.enable";

fn short() -> OptionName {
    SHORT.into()
}

fn bob() -> OptionName {
    OF_BOB.into()
}

#[test]
fn a_file_of_the_system_never_gives_its_own_option_for_the_one_of_a_user() {
    let module = Module::new(TEXT, ImportedBy::System);
    let missing = Some(EditError::NotFound);

    assert!(module.sets(&short()));
    assert!(!module.sets(&bob()));
    assert!(!module.stands_for(&short(), &bob()));
    assert!(!module.stands_alone(&bob(), "true"));
    assert_eq!(module.count_in_entry(&bob()), 0);

    assert_eq!(module.current(&bob()).err(), missing);
    assert_eq!(module.definition(&bob()).err(), missing);
    assert_eq!(module.remove_package(&bob(), &"git".into()).err(), missing);

    let changes = [
        module.written(&bob()),
        module.replace(&bob(), "true"),
        module.overwrite(&bob(), "true", Around::Replaced),
        module.rewrite(&bob(), "true"),
        module.remove(&bob()),
        module.remove_entry(&bob()),
        module.rename(&bob(), &"home-manager.users.bob.programs.git.on".into()),
        module
            .set_in_entry(&bob(), &[(bob(), "true".to_owned())])
            .map_err(|(_, error)| error),
    ];

    for change in changes {
        assert_eq!(change.err(), missing);
    }

    assert_eq!(
        module.insert(&bob(), "true").unwrap(),
        format!("{{ programs.git.enable = false; {OF_BOB} = true; }}")
    );
}

#[test]
fn the_full_name_wins_over_the_short_one() {
    let text = format!("{{ programs.git.enable = false; {OF_BOB} = false; }}");

    for imported_by in [
        ImportedBy::System,
        ImportedBy::HomeManager,
        ImportedBy::Unknown,
    ] {
        let module = Module::new(&text, imported_by);
        assert!(!module.stands_for(&short(), &bob()));
        assert!(module.stands_for(&bob(), &bob()));

        assert_eq!(
            module.replace(&bob(), "true").unwrap(),
            format!("{{ programs.git.enable = false; {OF_BOB} = true; }}")
        );
    }
}

#[test]
fn a_module_of_home_manager_leaves_out_the_user() {
    let marked = "{ home.username = \"bob\"; programs.git.enable = false; }";

    for (text, imported_by) in [
        (TEXT, ImportedBy::HomeManager),
        (marked, ImportedBy::Unknown),
    ] {
        let changed = text.replace("false", "true");
        let module = Module::new(text, imported_by);
        assert!(module.stands_for(&short(), &bob()));
        assert_eq!(module.current(&bob()), Ok(NixValue::Bool(false)));
        assert_eq!(module.rewrite(&bob(), "true").unwrap(), changed);

        let entry = "home-manager.users.bob.programs.git".into();
        let values = [(bob(), "true".to_owned())];
        assert_eq!(module.set_in_entry(&entry, &values).unwrap(), changed);
    }
}

#[test]
fn a_name_with_two_meanings_is_refused_when_nothing_tells_the_owner() {
    let module = Module::new(TEXT, ImportedBy::Unknown);

    assert!(!module.sets(&bob()));
    assert!(module.sets(&short()));

    for change in [
        module.replace(&bob(), "true"),
        module.rewrite(&bob(), "true"),
        module.remove(&bob()),
        module.rename(&bob(), &"home-manager.users.bob.programs.git.on".into()),
    ] {
        assert_eq!(change, Err(EditError::Owner));
    }
}

#[test]
fn an_option_of_an_entry_is_reported_as_the_file_names_it() {
    let module = Module::new("{ programs.git.enable = x; }", ImportedBy::HomeManager);
    let values = [(bob(), "true".to_owned())];

    assert_eq!(
        module.set_in_entry(&"home-manager.users.bob.programs.git".into(), &values),
        Err((short(), EditError::Expression))
    );
}

#[test]
fn the_text_tells_when_the_owner_is_not_known() {
    let option = "home-manager.users.bob.home.stateVersion".into();
    let sets = |text: &str, imported_by| Module::new(text, imported_by).sets(&option);

    for text in [
        "{ programs.home-manager.enable = true; home.stateVersion = 1; }",
        "{ programs = { home-manager.enable = true; }; home.stateVersion = 1; }",
    ] {
        assert!(sets(text, ImportedBy::Unknown), "{text}");
        assert!(sets(text, ImportedBy::HomeManager), "{text}");
    }

    for text in [
        "{ home-manager.useGlobalPkgs = true; home.stateVersion = 1; }",
        "{ config.home-manager.users.eve = { }; home.stateVersion = 1; }",
    ] {
        assert!(!sets(text, ImportedBy::Unknown), "{text}");
        assert!(!sets(text, ImportedBy::HomeManager), "{text}");
    }

    let import = "{ inputs, ... }: { imports = [ inputs.home-manager.nixosModules.default ]; home.stateVersion = 1; }";
    assert!(!sets(import, ImportedBy::Unknown));
    assert!(sets(import, ImportedBy::HomeManager));
}

#[test]
fn a_module_of_home_manager_has_another_config() {
    let text = "{ config, ... }: { programs.git.enable = config.x; }";
    let module = Module::new(text, ImportedBy::HomeManager);
    let other = Some(EditError::OtherConfig);
    let over = |value| module.overwrite(&bob(), value, Around::Kept);

    assert_eq!(module.definition(&bob()).err(), other);
    assert_eq!(over("config.y").err(), other);
    over("true").unwrap();
    assert!(!module.stands_alone(&bob(), "true"));

    let system = Module::new(text, ImportedBy::System);
    system.definition(&short()).unwrap();
    system
        .overwrite(&short(), "config.y", Around::Kept)
        .unwrap();
    assert!(system.stands_alone(&short(), "true"));
}

#[test]
fn a_setting_is_renamed_only_below_the_same_user() {
    let module = Module::new(TEXT, ImportedBy::HomeManager);
    let renamed = |to: &str| module.rename(&bob(), &to.into());

    assert_eq!(
        renamed("home-manager.users.bob.programs.git.on").unwrap(),
        "{ programs.git.on = false; }"
    );

    for other in ["home-manager.users.eve.programs.git.on", "programs.git.on"] {
        assert_eq!(renamed(other), Err(EditError::NoSharedSet), "{other}");
    }
}

#[test]
fn a_new_setting_goes_only_into_a_file_of_the_system() {
    let marked = "{ home.username = \"bob\"; }";
    let package = PackageAttr::from("git");

    for (text, imported_by) in [
        (marked, ImportedBy::Unknown),
        ("{ }", ImportedBy::HomeManager),
    ] {
        let module = Module::new(text, imported_by);
        assert_eq!(module.insert(&bob(), "true"), Err(EditError::HomeModule));
        assert_eq!(
            module.add_package(&"users.users.bob.packages".into(), &package),
            Err(EditError::HomeModule)
        );
    }

    for imported_by in [ImportedBy::System, ImportedBy::Unknown] {
        Module::new("{ }", imported_by)
            .insert(&bob(), "true")
            .unwrap();
    }
}
