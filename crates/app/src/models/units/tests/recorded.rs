use super::*;
use crate::hub::editor::Location;
use crate::hub::units::Setting;
use crate::models::recorded;

#[test]
fn the_model_is_recorded() {
    let mut model = loaded();
    open(&mut model, Some(entries("a line")));

    let opened = model.opened.as_mut().unwrap();
    let unread = Opened::new(key("nginx.service")).to_json();

    opened.origin = Some(Origin {
        places: vec![Location {
            file: "/flake/a.nix".into(),
            line: 3,
            display: "a.nix".to_owned(),
            local: true,
        }],
        settings: vec![
            Setting {
                name: "services.nginx.enable".into(),
                on: Some(true),
            },
            Setting {
                name: "services.nginx.package".into(),
                on: None,
            },
        ],
        ..Origin::default()
    });

    model.handle(UnitsMsg::NewFailures(vec![key("nginx.service")]));

    let shown = model.opened.as_ref().unwrap();
    recorded::check(
        "units",
        &[
            ("opened", shown.to_json()),
            ("opened", unread),
            ("opened", serde_json::json!({})),
            ("log", shown.log_json()),
            ("log", serde_json::json!({})),
            ("new_failures", model.new_failures()),
        ],
    );
}
