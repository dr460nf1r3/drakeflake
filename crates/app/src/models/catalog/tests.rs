mod recorded;

use drakeflake_catalog::{CatalogError, Category};

use super::*;

fn app(name: &str, summary: &str, category: Category) -> App {
    App {
        id: format!("org.{name}"),
        attr: name.to_lowercase(),
        name: name.to_owned(),
        summary: summary.to_owned(),
        description: vec!["One.".to_owned(), "Two.".to_owned()],
        categories: vec![category],
        icon: Some(format!("{name}.png")),
        theme_icon: Some(format!("org.{name}")),
        homepage: None,
    }
}

fn message(apps: Vec<App>) -> CatalogMsg {
    CatalogMsg::Loaded(Ok(Loaded::Shown {
        catalog: Catalog {
            languages: Languages::default(),
            built: "2026-02-19T09:15:59Z".to_owned(),
            apps,
        },
        icons: PathBuf::from("/my icons"),
    }))
}

fn apps() -> Vec<App> {
    vec![
        app("Kate", "Text editor", Category::Development),
        app("LibreSprite", "Edit a text of pixels", Category::Graphics),
        app("Texts", "Notes", Category::Office),
    ]
}

/// The version of the list was asked for already, so nothing starts `curl`.
fn shown(apps: Vec<App>) -> CatalogModel {
    let mut model = CatalogModel {
        newer: Newer::Asked,
        ..CatalogModel::default()
    };

    model.handle(message(apps));
    model
}

fn names(found: &Value) -> Vec<&str> {
    found
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["name"].as_str().unwrap())
        .collect()
}

#[test]
fn a_search_puts_names_first_and_needs_every_word() {
    let model = shown(apps());
    let search = |query: &str, category: &str| model.search(query.to_owned(), category.to_owned());

    assert_eq!(names(&search("text", "")), ["Texts", "Kate", "LibreSprite"]);
    assert_eq!(names(&search(" EDITOR kate ", "")), ["Kate"]);
    assert_eq!(names(&search("text", "graphics")), ["LibreSprite"]);
    assert_eq!(names(&search("", "")).len(), 3);
    assert_eq!(search("kate", "video"), json!([]));
}

#[test]
fn an_app_has_its_icon_as_an_address_and_its_description_as_text() {
    let model = shown(apps());
    let details = model.app("kate".to_owned(), "org.Kate".to_owned());

    assert_eq!(details["icon"], "file:///my%20icons/Kate.png");
    assert_eq!(details["theme_icon"], "org.Kate");
    assert_eq!(details["description"], "One.\n\nTwo.");
    assert_eq!(details["homepage"], "");
    assert_eq!(
        model.app("kate".to_owned(), "org.Texts".to_owned()),
        Value::Null
    );
}

#[test]
fn a_package_with_one_app_is_named_after_it() {
    let writer = App {
        attr: "office".to_owned(),
        ..app("Writer", "Letters", Category::Office)
    };

    let calc = App {
        id: "org.Calc".to_owned(),
        ..writer.clone()
    };

    let model = shown([apps(), vec![writer, calc]].concat());
    let details = |attr: &str, id: &str| model.app(attr.to_owned(), id.to_owned());

    assert_eq!(details("kate", "")["name"], "Kate");
    assert_eq!(details("office", ""), Value::Null);
    assert_eq!(details("office", "org.Calc")["name"], "Writer");
}

#[test]
fn the_same_list_again_does_not_scroll_the_page() {
    let mut model = shown(apps());
    let revision = model.revision();

    model.handle(message(apps()));
    assert_eq!(model.revision(), revision);

    model.handle(message(Vec::new()));
    assert_ne!(model.revision(), revision);
}

#[test]
fn a_failed_refresh_keeps_the_list_and_the_offer() {
    let mut model = shown(apps());
    model.handle(CatalogMsg::NewerFound);
    model.downloading = true;
    model.handle(CatalogMsg::Downloaded(Err(CatalogError::NoApps)));

    assert!(!model.downloading() && model.newer());
    assert_eq!((model.state(), model.count()), ("ready".to_owned(), 3_i32));
    assert_eq!(model.error(), "The list of apps is empty.");
}

#[test]
fn a_finished_download_is_not_offered_again_while_it_is_read() {
    let mut model = CatalogModel::default();
    model.handle(CatalogMsg::Loaded(Ok(Loaded::Absent)));
    model.downloading = true;
    model.handle(CatalogMsg::Downloaded(Ok(())));

    assert_eq!(model.state(), "loading");
}
