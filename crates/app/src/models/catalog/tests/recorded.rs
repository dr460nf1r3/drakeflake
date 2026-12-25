use drakeflake_catalog::{App, Category};

use super::{Value, app, apps, shown};
use crate::models::recorded;

#[test]
fn the_model_is_recorded() {
    let mut apps = apps();
    apps.push(App {
        homepage: Some("https://example.org".to_owned()),
        ..app("Krita", "Paint", Category::Graphics)
    });

    let model = shown(apps);

    recorded::check(
        "catalog",
        &[
            ("search", model.search("krita".to_owned(), String::new())),
            ("app", model.app("krita".to_owned(), "org.Krita".to_owned())),
            ("app", Value::Null),
        ],
    );
}
