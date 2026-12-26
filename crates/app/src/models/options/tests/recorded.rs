use drakeflake_store::OptionDecl;
use serde_json::json;

use super::entries::{answer, model as with_entries};
use super::intent::every_kind;
use super::values::{info, model as model_of};
use crate::models::options::recommend::tests::hardware;
use crate::models::options::{OptionModel, View, recommend};
use crate::models::recorded;

/// A number with a value, a choice without one, and an option that reads a file.
fn plain() -> OptionModel {
    let port = OptionDecl {
        type_name: "16 bit unsigned integer; between 0 and 65535 (both inclusive)".to_owned(),
        description: "The port.".to_owned(),
        example_text: Some("80".to_owned()),
        declarations: vec!["nixos/modules/a.nix".to_owned()],
        ..info("a.port", Some("22"))
    };

    let mode = OptionDecl {
        type_name: "null or one of \"on\", \"off\"".to_owned(),
        ..info("a.mode", None)
    };

    model_of(
        View::Search,
        vec![port, mode, info("a.passwordFile", None)],
        r#"{ "a.port": { "v": 80, "u": ["/flake/a.nix"] } }"#,
    )
}

#[test]
fn the_model_is_recorded() {
    let plain = plain();
    let mut model = with_entries();
    let hosts = || "nginx.hosts".to_owned();
    let unread = model.entries(hosts());
    answer(&mut model, "nginx.hosts", &[("beta", &["root"])], &[]);

    recorded::check(
        "options",
        &[
            ("top", plain.top("a.port".to_owned(), 5)),
            ("related", every_kind()),
            ("recommendation_options", recommend::tests::read_options()),
            ("recommendations", recommend::tests::every_form()),
            ("hardware_options", hardware::read_options()),
            ("hardware_checks", hardware::every_form()),
            ("namespaces", plain.namespaces()),
            ("details", plain.details("a.port".to_owned())),
            ("details", plain.details("a.mode".to_owned())),
            ("details", plain.details("a.gone".to_owned())),
            ("details", model.details("nginx.hosts.beta.root".to_owned())),
            (
                "details",
                model.details("users.users.alice.initialPassword".to_owned()),
            ),
            ("file_options", plain.file_options()),
            ("entries", model.entries(hosts())),
            ("entries", unread),
            (
                "entry_fields",
                model.entry_fields("nginx.hosts.beta".to_owned(), json!([])),
            ),
        ],
    );
}
