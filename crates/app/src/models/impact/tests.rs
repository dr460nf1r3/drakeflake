use super::*;

#[test]
fn the_page_reads_the_firewall_and_the_session_from_an_impact() {
    let mut impact = Impact {
        firewall: Some(FirewallChange::Ports {
            opened: vec![drakeflake_impact::Port {
                ports: "22".to_owned(),
                protocol: "tcp",
                interface: None,
            }],
            closed: Vec::new(),
        }),
        ..Impact::default()
    };

    impact.units.restart = vec!["display-manager.service".parse().unwrap()];

    let json = impact_json(&impact);
    assert_eq!(json["firewall"]["opened"][0], "22/tcp");
    assert_eq!(json["session"][0], "display-manager.service");
    assert_eq!(json["units"]["restart"][0], "display-manager.service");
    assert_eq!(impact_json(&Impact::default())["firewall"], Value::Null);
}
