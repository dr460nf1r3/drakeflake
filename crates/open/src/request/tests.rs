use super::*;

#[test]
fn a_request_carries_nothing_but_the_known_fields() {
    let request = OpenRequest {
        section: Some(Section::Fleet),
        target: Some("Servers".to_owned()),
        ..OpenRequest::default()
    };

    let text = serde_json::to_string(&request).unwrap();
    assert_eq!(
        text,
        r#"{"section":"fleet","target":"Servers","token":null}"#
    );
    assert_eq!(serde_json::from_str::<OpenRequest>(&text).unwrap(), request);

    for refused in [
        r#"{"section":"/etc/passwd"}"#,
        r#"{"command":"reboot"}"#,
        r#"{"option":"a\nb"}"#,
        r#"{"package":"hello; reboot"}"#,
        "changes",
        "",
    ] {
        assert!(
            serde_json::from_str::<OpenRequest>(refused).is_err(),
            "{refused:?}"
        );
    }
}

#[test]
fn an_option_and_a_package_survive_the_trip() {
    let request = OpenRequest {
        option: Some(
            "home-manager.users.alice.programs.git.enable"
                .parse()
                .unwrap(),
        ),
        package: Some("python3Packages.numpy".parse().unwrap()),
        home_user: Some("alice".to_owned()),
        ..OpenRequest::default()
    };

    let text = serde_json::to_string(&request).unwrap();
    assert_eq!(serde_json::from_str::<OpenRequest>(&text).unwrap(), request);
}

#[test]
fn names_are_checked() {
    let long = "x".repeat(MAX_NAME_BYTES + 1);

    for name in ["services.nginx.virtualHosts.<name>.root", "a.\"b c\".d"] {
        assert_eq!(name.parse::<OpenOption>().unwrap().as_str(), name);
    }

    for name in ["", " ", "a\u{1b}[31m", &long] {
        assert_eq!(name.parse::<OpenOption>(), Err(BadName::Option), "{name:?}");
    }

    for attr in ["firefox", "0ad", "kdePackages.kate", "fcitx5-with-addons"] {
        assert_eq!(attr.parse::<OpenPackage>().unwrap().as_str(), attr);
    }

    for attr in ["", ".", "a..b", "a b", "../etc", "--option", "$(id)", &long] {
        assert_eq!(
            attr.parse::<OpenPackage>(),
            Err(BadName::Package),
            "{attr:?}"
        );
    }
}
