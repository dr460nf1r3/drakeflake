use super::*;

const LIST: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<components version="1.0" origin="nixos-unstable" time="2026-02-19T09:15:59Z">
<component type="desktop-application">
  <id>org.example.Paint</id>
  <name xml:lang="de">Malen</name>
  <name>Paint</name>
  <name xml:lang="de-AT">Malerei</name>
  <summary>Draw &amp; paint &#38; more</summary>
  <summary xml:lang="fr">Dessiner</summary>
  <developer id="org.example"><name>Somebody</name></developer>
  <description xml:lang="fr"><p>Dessiner</p></description>
  <description>
    <p>Draws
      <em>pictures</em>.</p>
    <ul>
      <li>Layers</li>
      <li></li>
    </ul>
  </description>
  <pkgname>kdePackages.paint</pkgname>
  <icon type="cached" width="48" height="48">small.png</icon>
  <icon type="cached" width="64" height="64">paint.png</icon>
  <icon type="stock">paint</icon>
  <url type="bugtracker">https://bugs.example.org</url>
  <url type="homepage">https://example.org/?a=1&amp;b=2</url>
  <categories><category>Qt</category><category>Graphics</category></categories>
  <screenshots><screenshot><caption>name</caption><image>https://example.org/a.png</image></screenshot></screenshots>
  <content_rating type="oars-1.1"/>
</component>
<component type="addon"><id>x</id><name>Add-on</name><pkgname>x</pkgname></component>
<component type="desktop-application"><id>nameless</id><pkgname>nameless</pkgname></component>
<component type="console-application">
  <id>evil</id><name>&#x202e;Evil&#x1b;[31m</name><pkgname>evil</pkgname>
  <icon type="cached" width="64" height="64">../../evil.png</icon>
  <icon type="stock">file:///etc/passwd</icon>
  <url type="homepage">file:///etc/passwd</url>
</component>
</components>"#;

fn read(text: &str, tags: &[&str]) -> Result<Catalog, CatalogError> {
    let tags: Vec<String> = tags.iter().map(|&tag| tag.to_owned()).collect();

    parse(text.as_bytes(), &Languages::new(&tags))
}

fn paint(tags: &[&str]) -> App {
    let apps = read(LIST, tags).unwrap().apps;

    apps.into_iter()
        .find(|app| app.id == "org.example.Paint")
        .unwrap()
}

#[test]
fn an_app_keeps_what_the_page_shows() {
    let catalog = read(LIST, &[]).unwrap();
    assert_eq!(catalog.built, "2026-02-19T09:15:59Z");
    assert_eq!(catalog.apps.len(), 2);

    assert_eq!(
        paint(&[]),
        App {
            id: "org.example.Paint".to_owned(),
            attr: "kdePackages.paint".to_owned(),
            name: "Paint".to_owned(),
            summary: "Draw & paint & more".to_owned(),
            description: vec!["Draws pictures.".to_owned(), "• Layers".to_owned()],
            categories: vec![Category::Graphics],
            icon: Some("paint.png".to_owned()),
            theme_icon: Some("paint".to_owned()),
            homepage: Some("https://example.org/?a=1&b=2".to_owned()),
        }
    );
}

#[test]
fn the_closest_language_wins_and_english_fills_the_gaps() {
    let austrian = paint(&["de_AT", "de"]);
    assert_eq!(austrian.name, "Malerei");
    assert_eq!(austrian.summary, "Draw & paint & more");

    assert_eq!(paint(&["de-DE", "de"]).name, "Malen");
    assert_eq!(paint(&["en-US", "en", "de", "fr"]).name, "Paint");
    assert_eq!(paint(&["C"]).name, "Paint");
}

#[test]
fn text_of_strangers_loses_what_could_mislead() {
    let catalog = read(LIST, &[]).unwrap();
    let evil = catalog.apps.iter().find(|app| app.id == "evil").unwrap();

    assert_eq!(evil.name, "Evil[31m");
    assert_eq!(
        (&evil.icon, &evil.theme_icon, &evil.homepage),
        (&None, &None, &None)
    );
}

#[test]
fn an_incomplete_list_is_refused() {
    let half = LIST.split("<developer").next().unwrap();

    assert!(matches!(read(half, &[]), Err(CatalogError::CutOff)));
    assert!(matches!(
        read("<components></p>", &[]),
        Err(CatalogError::Xml(_))
    ));
}
