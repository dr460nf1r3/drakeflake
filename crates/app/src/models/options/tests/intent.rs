use drakeflake_intent::{Entry, IntentSearch};
use drakeflake_store::OptionDecl;
use serde_json::{Value, json};

use super::values::model;
use crate::models::options::{OptionModel, View};

const HOME: &str = "home-manager.users.alice.";

fn option(name: &str, description: &str) -> OptionDecl {
    OptionDecl {
        name: name.into(),
        description: description.to_owned(),
        type_name: "boolean".to_owned(),
        ..OptionDecl::default()
    }
}

fn system() -> OptionModel {
    let options = [
        (
            "networking.hostName",
            "The name of the machine, also shown at the ssh prompt.",
        ),
        ("services.openssh.enable", "Whether to enable OpenSSH."),
        ("services.openssh.ports", "The ports of the ssh daemon."),
        ("services.printing.enable", "Whether to enable CUPS."),
        ("services.tlp.enable", "Whether to enable the power daemon."),
        ("services.upower.enable", "Reads the state of the battery."),
    ];

    model(
        View::Search,
        options
            .map(|(name, description)| option(name, description))
            .to_vec(),
        "{}",
    )
}

fn home() -> OptionModel {
    let options = ["programs.git.enable", "services.gammastep.enable"]
        .map(|name| option(&format!("{HOME}{name}"), "Adjusts it."));

    model(View::Home, options.to_vec(), "{}")
}

fn names(model: &OptionModel) -> Vec<&str> {
    model.rows.iter().map(|row| row.name.as_str()).collect()
}

/// A hit of each kind, for the recording.
pub fn every_kind() -> Value {
    let recipe = Entry {
        id: "battery".to_owned(),
        title: "Make my laptop battery last longer".to_owned(),
        words: vec!["battery".to_owned()],
    };

    let intent = IntentSearch::new(vec![recipe]).unwrap();
    json!(system().related_hits(&intent, "battery", 3))
}

#[test]
fn a_query_with_a_match_gives_the_same_options_as_before() {
    let mut model = system();

    for (query, expected) in [
        (
            "ssh",
            &[
                "services.openssh.enable",
                "services.openssh.ports",
                "networking.hostName",
            ][..],
        ),
        (
            "services.openssh",
            &["services.openssh.enable", "services.openssh.ports"],
        ),
        ("openssh ports", &["services.openssh.ports"]),
        ("hostname", &["networking.hostName"]),
        ("printing enable", &["services.printing.enable"]),
        ("battery", &["services.upower.enable"]),
    ] {
        model.search(query.to_owned());

        assert_eq!(names(&model), expected, "{query}");
        assert!(!model.any_word(), "{query}");
        assert_eq!(model.top(query.to_owned(), 5)["any_word"], false);
    }

    model.search(String::new());
    assert_eq!((model.total(), model.any_word()), (6_i32, false));
}

#[test]
fn a_query_without_a_match_falls_back_to_some_of_its_words() {
    let mut model = system();
    model.search("how do I turn on ssh for my sister".to_owned());

    assert_eq!(names(&model)[0], "services.openssh.ports");
    assert!(model.any_word());
    assert_eq!(
        model.top("ssh sister".to_owned(), 5)["any_word"],
        Value::Bool(true)
    );

    for query in ["zz-no-such-word", "how to"] {
        model.search(query.to_owned());
        assert_eq!((model.total(), model.any_word()), (0_i32, false), "{query}");
    }
}

#[test]
fn the_list_of_set_options_never_falls_back() {
    let snapshot = r#"{ "services.openssh.enable": { "v": true, "u": ["/a.nix"] } }"#;
    let options = vec![option("services.openssh.enable", "")];
    let mut configured = model(View::Configured, options, snapshot);

    configured.search("openssh sister".to_owned());
    assert_eq!((configured.total(), configured.any_word()), (0_i32, false));
}

#[test]
fn a_goal_leads_to_the_options_of_this_system() {
    assert_eq!(
        system().related("make my laptop battery last longer".to_owned(), 3),
        json!([{
            "kind": "option",
            "target": "services.tlp.enable",
            "label": "services.tlp.enable",
            "title": "Make the battery last longer",
            "words": ["battery", "last", "longer"],
        }, {
            "kind": "recipe",
            "target": "battery",
            "label": "",
            "title": "Make my laptop battery last longer",
            "words": ["battery", "last", "longer"],
        }])
    );
}

#[test]
fn a_goal_with_a_recipe_leads_to_it() {
    for (query, recipe) in [
        ("play steam games", "steam"),
        ("flatpak", "flathub"),
        ("battery", "battery"),
    ] {
        let hit = &system().related(query.to_owned(), 3)[0];

        assert_eq!(hit["kind"], "recipe", "{query}");
        assert_eq!(hit["target"], recipe, "{query}");
    }

    assert_eq!(
        system().related("printer".to_owned(), 3)[0]["kind"],
        "option"
    );
}

#[test]
fn a_home_option_is_shown_without_its_user() {
    let hits = home().related("blue light".to_owned(), 3);

    assert_eq!(
        hits[0]["target"],
        "home-manager.users.alice.services.gammastep.enable"
    );
    assert_eq!(hits[0]["label"], "services.gammastep.enable");
}
