mod details;
mod entries;
mod intent;
mod recorded;
mod tree;
mod values;

use std::collections::HashSet;

use drakeflake_store::NamespaceCount;

use super::rows::{OptionRow, short_path};
use super::tree::visible_nodes;

#[test]
fn store_paths_are_shortened() {
    assert_eq!(
        short_path("/nix/store/abc123-source/hosts/laptop.nix"),
        "hosts/laptop.nix"
    );
    assert_eq!(
        short_path("/etc/nixos/configuration.nix"),
        "/etc/nixos/configuration.nix"
    );
    assert_eq!(short_path("/nix/store/only-name"), "/nix/store/only-name");
}

#[test]
fn namespaces_keep_their_json_shape() {
    let count = |name: &str, count| NamespaceCount {
        name: name.to_owned(),
        count,
    };

    let rows = super::namespace_rows(vec![count("services", 1234), count("boot", 7)]);

    assert_eq!(
        rows,
        serde_json::json!([
            { "name": "services", "count": 1234_usize },
            { "name": "boot", "count": 7_usize },
        ])
    );
}

#[test]
fn collapsed_folders_hide_their_contents() {
    let node = |name: &str, has_children: bool| OptionRow {
        name: name.to_owned(),
        has_children,
        ..OptionRow::default()
    };

    let nodes = [
        node("services", true),
        node("services.openssh", true),
        node("services.openssh.enable", false),
        node("services.xserver", true),
        node("services.xserver.enable", false),
        node("servicesExtra", false),
    ];

    let shown = |collapsed: &[&str]| {
        let collapsed: HashSet<String> = collapsed.iter().map(|name| (*name).to_owned()).collect();
        visible_nodes(&nodes, &collapsed)
            .into_iter()
            .map(|row| format!("{}{}", row.name, if row.open { "" } else { " (closed)" }))
            .collect::<Vec<_>>()
    };

    assert_eq!(shown(&[]).len(), 6);
    assert_eq!(
        shown(&["services.openssh"]),
        [
            "services",
            "services.openssh (closed)",
            "services.xserver",
            "services.xserver.enable",
            "servicesExtra"
        ]
    );

    assert_eq!(shown(&["services"]), ["services (closed)", "servicesExtra"]);
}
