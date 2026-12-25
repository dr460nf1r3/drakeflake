use super::*;

#[test]
fn an_id_leads_back_to_its_request() {
    let home: OpenRequest = "home:alice:home-manager.users.alice.programs.git.enable"
        .parse::<Hit>()
        .unwrap()
        .into();

    assert_eq!(home.home_user.as_deref(), Some("alice"));
    assert_eq!(
        home.option.unwrap().as_str(),
        "home-manager.users.alice.programs.git.enable"
    );

    for id in [
        "option:services.openssh.enable",
        "home:alice:programs.git.enable",
        "package:python3Packages.numpy",
        "page:pulls",
    ] {
        assert_eq!(id.parse::<Hit>().unwrap().to_string(), id);
    }
}

#[test]
fn a_foreign_id_is_refused() {
    for id in [
        "",
        "firefox",
        "run:reboot",
        "option:",
        "home:alice",
        "home::programs.git.enable",
        "package:hello; reboot",
        "page:/etc/passwd",
    ] {
        assert!(id.parse::<Hit>().is_err(), "{id:?}");
    }
}
