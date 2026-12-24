use super::*;

const RECORDED: &str = r#"{"alpha":{"allowLocalDeployment":false,"buildOnTarget":false,"disks":["/dev/vda"],"hostName":"alpha","keys":["web.env"],"replaceUnknownProfiles":true,"system":"x86_64-linux","tags":["web","edge"],"targetHost":"192.0.2.11","targetPort":null,"targetUser":"root"},"beta":{"allowLocalDeployment":false,"buildOnTarget":true,"disks":[],"hostName":"beta","keys":[],"replaceUnknownProfiles":true,"system":"x86_64-linux","tags":["db"],"targetHost":"192.0.2.12","targetPort":2222,"targetUser":"deploy"},"gamma":{"allowLocalDeployment":true,"buildOnTarget":false,"disks":[],"hostName":"nixos","keys":[],"replaceUnknownProfiles":true,"system":"x86_64-linux","tags":["web"],"targetHost":null,"targetPort":null,"targetUser":"root"}}"#;

fn parsed() -> Vec<Node> {
    parse_nodes(RECORDED).unwrap()
}

#[test]
fn recorded_node_list_parses_sorted_by_name() {
    let nodes = parsed();
    let names: Vec<&str> = nodes.iter().map(|node| node.name.as_str()).collect();

    assert_eq!(names, ["alpha", "beta", "gamma"]);
    assert_eq!(
        nodes[0],
        Node {
            name: "alpha".into(),
            target_host: Some("192.0.2.11".into()),
            target_port: None,
            target_user: Some("root".into()),
            tags: vec!["web".into(), "edge".into()],
            build_on_target: false,
            allow_local_deployment: false,
            replace_unknown_profiles: true,
            keys: vec!["web.env".into()],
            system: "x86_64-linux".into(),
            host_name: Some("alpha".into()),
            disks: vec!["/dev/vda".into()],
            broken: None,
        }
    );
    assert!(nodes[1].build_on_target);
    assert_eq!(nodes[1].target_port, Some(2222));
    assert!(nodes[2].allow_local_deployment);
}

#[test]
fn target_joins_user_host_and_port() {
    let nodes = parsed();

    assert_eq!(nodes[0].target().as_deref(), Some("root@192.0.2.11"));
    assert_eq!(nodes[1].target().as_deref(), Some("deploy@192.0.2.12:2222"));
    assert_eq!(nodes[2].target(), None);
}

#[test]
fn target_brackets_an_ipv6_host() {
    let node = Node {
        target_host: Some("2001:db8::1".into()),
        target_port: Some(22),
        ..Node::default()
    };

    assert_eq!(node.target().as_deref(), Some("[2001:db8::1]:22"));
}

#[test]
fn empty_host_counts_as_local_only() {
    let node = Node {
        target_host: Some(String::new()),
        ..Node::default()
    };

    assert_eq!(node.target(), None);
}

#[test]
fn this_machine_matches_name_or_host_name() {
    let nodes = parsed();

    assert!(nodes[0].is_this_machine(Some("alpha")));
    assert!(nodes[2].is_this_machine(Some("gamma")));
    assert!(nodes[2].is_this_machine(Some("nixos")));
    assert!(!nodes[1].is_this_machine(Some("alpha")));
    assert!(!nodes[0].is_this_machine(None));
    assert!(!nodes[0].is_this_machine(Some("")));
}

#[test]
fn a_host_name_that_several_nodes_share_names_no_machine() {
    let node = |name: &str, host_name: &str| Node {
        name: name.to_owned(),
        host_name: Some(host_name.to_owned()),
        ..Node::default()
    };

    let here = |mut nodes: Vec<Node>, local: &str| -> Vec<String> {
        drop_shared_host_names(&mut nodes);
        nodes
            .into_iter()
            .filter(|found| found.is_this_machine(Some(local)))
            .map(|found| found.name)
            .collect()
    };

    let shared = vec![node("alpha", "nixos"), node("beta", "nixos")];
    let named = vec![node("alpha", "beta"), node("beta", "beta")];
    let single = vec![node("alpha", "nixos"), node("beta", "beta")];

    assert_eq!(here(shared, "nixos"), Vec::<String>::new());
    assert_eq!(here(named, "beta"), ["beta"]);
    assert_eq!(here(single, "nixos"), ["alpha"]);
}

#[test]
fn missing_fields_take_defaults() {
    let nodes = parse_nodes(r#"{"delta":{}}"#).unwrap();

    assert_eq!(
        nodes,
        [Node {
            name: "delta".into(),
            ..Node::default()
        }]
    );
}

#[test]
fn an_ipv6_host_shows_in_one_pair_of_brackets() {
    for host in ["2001:db8::1", "[2001:db8::1]"] {
        let node = Node {
            target_host: Some(host.to_owned()),
            target_port: Some(2222),
            ..Node::default()
        };

        assert_eq!(node.target().as_deref(), Some("[2001:db8::1]:2222"));
    }
}

#[test]
fn hostile_text_stays_text() {
    let nodes =
        parse_nodes(r#"{"<b>x</b>":{"tags":["<i>t</i>"],"targetHost":"-oProxyCommand=x"}}"#)
            .unwrap();

    assert_eq!(nodes[0].name, "<b>x</b>");
    assert_eq!(nodes[0].tags, ["<i>t</i>"]);
}

#[test]
fn malformed_output_is_an_error() {
    for bad in [
        "",
        "[]",
        "{\"alpha\":1}",
        r#"{"alpha":{"targetPort":70000}}"#,
        "{\"alpha\":{",
    ] {
        assert!(
            matches!(parse_nodes(bad), Err(FleetError::BadOutput(_))),
            "{bad}"
        );
    }
}

#[test]
fn node_round_trips_through_json() {
    let nodes = parsed();
    let text = serde_json::to_string(&nodes).unwrap();

    assert_eq!(serde_json::from_str::<Vec<Node>>(&text).unwrap(), nodes);
}

#[test]
fn broken_node_parses_with_defaults() {
    let nodes = parse_nodes(r#"{"delta":{"broken":{}}}"#).unwrap();

    assert_eq!(nodes[0].name, "delta");
    assert_eq!(nodes[0].broken, Some(Broken::default()));
    assert_eq!(nodes[0].target(), None);
}
