use super::*;

#[test]
fn every_section_is_read_back_by_its_name() {
    for section in Section::ALL {
        assert_eq!(section.as_str().parse(), Ok(section));
    }

    "settings".parse::<Section>().unwrap_err();
}

#[test]
fn a_request_carries_nothing_but_the_known_fields() {
    let request = OpenRequest {
        section: Some(Section::Fleet),
        target: Some("Servers".to_owned()),
        ..OpenRequest::default()
    };

    let text = serde_json::to_string(&request).unwrap();
    assert!(!text.contains("specialisation"), "{text}");
    assert_eq!(serde_json::from_str::<OpenRequest>(&text).unwrap(), request);

    for refused in [
        r#"{"section":"/etc/passwd"}"#,
        r#"{"command":"reboot"}"#,
        "changes",
        "",
    ] {
        assert!(
            serde_json::from_str::<OpenRequest>(refused).is_err(),
            "{refused:?}"
        );
    }
}
