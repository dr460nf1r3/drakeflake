use drakeflake_state::{ManagedOption, ManagedState};

use super::super::names::{path_expression, used_secret};
use super::super::usage::{UseError, remove, takes_secret, use_in};
use super::*;

const PASSWORD: &str = "users.users.alice.hashedPasswordFile";

fn plan(options: &[(&str, &str)]) -> ManagedState {
    ManagedState {
        options: options
            .iter()
            .map(|(name, input)| ((*name).into(), ManagedOption::typed("string", *input)))
            .collect(),
        ..ManagedState::default()
    }
}

#[test]
fn a_name_survives_its_way_into_an_option_and_back() {
    for name in ["wifi", "wifi/home", "a.b", "a\"b", "${x}", "let"] {
        let secret = SecretName::new(Some("al.ice"), name);

        assert_eq!(
            SecretName::of(&secret.option("owner")),
            Some((secret.clone(), "owner".to_owned()))
        );
        assert_eq!(
            SecretName::of(&secret.entry()),
            Some((secret, String::new()))
        );
        assert_eq!(used_secret(&path_expression(name)).as_deref(), Some(name));
    }

    assert_eq!(SecretName::of(&"sops.defaultSopsFile".into()), None);
    assert_eq!(used_secret("config.sops.secrets.wifi.owner"), None);
}

#[test]
fn only_options_of_the_system_that_take_a_file_are_offered() {
    assert!(takes_secret("services.vaultwarden.environmentFile"));
    assert!(takes_secret(PASSWORD));
    assert!(!takes_secret("services.nginx.enable"));
    assert!(!takes_secret(
        "home-manager.users.alice.services.x.passwordFile"
    ));
}

#[test]
fn an_option_reads_the_path_of_the_secret() {
    let secrets = [secret("wifi/home", "wifi/home", None)];
    let option = "services.x.passwordFile".into();

    let set = use_in(
        "wifi/home",
        &option,
        "null or absolute path",
        &ManagedState::default(),
        secrets.iter(),
    )
    .unwrap();

    let [(name, Some(value))] = set.as_slice() else {
        panic!("{set:?}");
    };

    assert_eq!(*name, option);
    assert_eq!(value.input, "config.sops.secrets.\"wifi/home\".path");
}

#[test]
fn a_password_makes_the_secret_ready_before_the_users() {
    let mut placed = secret("alice", "alice", None);
    placed.secret.owner = "alice".into();
    let option = PASSWORD.into();
    let own = plan(&[("sops.secrets.alice.owner", "alice")]);

    let set = use_in(
        "alice",
        &option,
        "null or string",
        &own,
        [placed.clone()].iter(),
    )
    .unwrap();

    let names: Vec<_> = set
        .iter()
        .map(|(name, value)| (name.as_str(), value.is_some()))
        .collect();

    assert_eq!(
        names,
        [
            (PASSWORD, true),
            ("sops.secrets.alice.neededForUsers", true),
            ("sops.secrets.alice.owner", false),
            ("sops.secrets.alice.group", false),
            ("sops.secrets.alice.mode", false),
        ]
    );

    // The owner stands in a file of the user, where nothing can take it out.
    let refused = use_in(
        "alice",
        &option,
        "null or string",
        &ManagedState::default(),
        [placed].iter(),
    );

    assert_eq!(refused, Err(UseError::Owned("alice".into())));
}

#[test]
fn a_secret_of_home_manager_is_no_secret_of_the_system() {
    let mut placed = secret("mail", "mail", None);
    placed.secret.user = Some("alice".into());

    let refused = use_in(
        "mail",
        &"services.x.passwordFile".into(),
        "",
        &ManagedState::default(),
        [placed].iter(),
    );

    assert_eq!(refused, Err(UseError::NoSecret("mail".into())));
}

#[test]
fn a_secret_goes_with_all_its_options_unless_one_reads_it() {
    let mut plan = plan(&[
        ("sops.secrets.wifi.owner", "alice"),
        ("sops.secrets.wifi.mode", "0400"),
        ("sops.secrets.wifi2.mode", "0400"),
    ]);

    let wifi = SecretName::new(None, "wifi");

    let set = remove(&wifi, &plan).unwrap();
    assert_eq!(set.len(), 2);
    assert!(set.iter().all(|(_, value)| value.is_none()));

    plan.options.insert(
        "services.x.passwordFile".into(),
        ManagedOption::typed("", "config.sops.secrets.wifi.path"),
    );
    assert_eq!(
        remove(&wifi, &plan),
        Err(UseError::UsedBy("services.x.passwordFile".into()))
    );
}

#[test]
fn a_secret_read_in_a_specialisation_or_by_an_option_of_a_home_stays() {
    const READS: &str = "config.sops.secrets.wifi.path";
    const OF_ALICE: &str = "home-manager.users.alice.programs.x.passwordFile";

    let used = |secret: &SecretName, plan: &ManagedState| {
        matches!(remove(secret, plan), Err(UseError::UsedBy(_)))
    };

    let system = SecretName::new(None, "wifi");
    let alice = SecretName::new(Some("alice"), "wifi");

    let mut gaming = ManagedState::default();
    gaming.specialisations.insert(
        "gaming".parse().unwrap(),
        plan(&[("services.x.passwordFile", READS)]),
    );
    assert!(used(&system, &gaming));
    assert!(!used(&alice, &gaming));

    assert!(used(&system, &plan(&[(OF_ALICE, READS)])));

    let own = plan(&[(
        OF_ALICE,
        "config.home-manager.users.alice.sops.secrets.wifi.path",
    )]);

    assert!(used(&alice, &own));
    assert!(!used(&system, &own));
    assert!(!used(&SecretName::new(Some("bob"), "wifi"), &own));
}
