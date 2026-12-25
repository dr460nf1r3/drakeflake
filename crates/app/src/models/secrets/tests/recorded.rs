use drakeflake_flake::SopsScope;

use super::*;
use crate::hub::PlacedScope;
use crate::models::recorded;

#[test]
fn the_model_is_recorded() {
    let mut model = SecretsModel::new(hub_with(Some(Target {
        flake: "/flake".to_owned(),
        host: "alpha".into(),
        kind: SystemKind::NixOs,
    })));

    model.files = Some(vec![file("a.yaml", Format::Yaml, &["wifi", "old"])]);
    model.declared = Some(Declared {
        secrets: vec![
            secret("wifi", "wifi", Some("a.yaml")),
            secret("shared", "x", None),
        ],
        scopes: vec![PlacedScope {
            scope: SopsScope::default(),
            file: None,
        }],
        users: vec!["alice".to_owned()],
        groups: vec!["wheel".to_owned()],
        services: vec!["nginx".to_owned()],
        logins: vec!["alice".to_owned()],
        ..Declared::default()
    });

    recorded::check(
        "secrets",
        &[
            ("host", model.host()),
            ("search", model.search(String::new())),
            ("usable", model.usable()),
        ],
    );
}
