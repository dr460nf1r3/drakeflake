use super::*;
use crate::package::Kind;

fn index() -> PackageIndex {
    let entry = |attr: &str, version: &str, description: &str| Package {
        attr: attr.into(),
        version: version.to_owned(),
        description: description.to_owned(),
    };

    PackageIndex::from_entries(vec![
        entry("ffmpeg", "8.0", "Plays media"),
        entry("ffmpeg_7", "7.1", "Plays media"),
        entry("ffmpeg_8", "8.0", "Plays media"),
        entry("ffmpeg-full", "8.0", "Plays media"),
        entry("ffmpeg_10", "10.0", "Plays media"),
        entry("unrelated-player", "1.0", "Plays media"),
        entry("hello", "2.12", "Greets"),
        entry("openssl", "3.6", "TLS"),
        entry("libressl", "4.0", "TLS of OpenBSD"),
        entry("jdk", "21.0", "Runs Java"),
        entry("jdk21", "21.0", "Runs Java"),
        entry("zulu", "21.0", "Runs Java by Azul"),
        entry("bare", "1", ""),
        entry("empty", "1", ""),
    ])
}

fn argument(attr: &str) -> ArgumentInfo {
    ArgumentInfo {
        name: "x".parse().unwrap(),
        kind: Kind::Package,
        guessed: false,
        note: String::new(),
        current: String::new(),
        computed: false,
        attr: Some(attr.into()),
        sets: Vec::new(),
        nullable: false,
        choices: Vec::new(),
        related: Vec::new(),
    }
}

fn attrs(found: &[Suggestion]) -> Vec<&str> {
    found.iter().map(|found| found.attr.as_str()).collect()
}

#[test]
fn the_current_package_comes_first_and_then_its_newest_version() {
    let found = suggestions(&argument("ffmpeg"), &index());

    assert_eq!(
        attrs(&found),
        [
            "ffmpeg",
            "ffmpeg_10",
            "ffmpeg-full",
            "ffmpeg_7",
            "unrelated-player"
        ]
    );
    assert!(found[0].current && !found[1].current);
}

#[test]
fn another_project_is_only_suggested_when_this_nixpkgs_has_it() {
    let found = suggestions(&argument("openssl"), &index());

    assert_eq!(attrs(&found), ["openssl", "libressl"]);
    assert!(found[1].other_project);
}

#[test]
fn a_name_with_a_version_has_the_replacements_of_the_plain_one() {
    let found = suggestions(&argument("jdk21"), &index());

    assert_eq!(attrs(&found), ["jdk21", "zulu"]);
}

#[test]
fn packages_without_a_description_are_not_variants_of_each_other() {
    assert_eq!(attrs(&suggestions(&argument("bare"), &index())), ["bare"]);
}

#[test]
fn a_set_is_replaced_by_a_set() {
    let argument = ArgumentInfo {
        sets: vec!["llvmPackages".into(), "llvmPackages_20".into()],
        ..argument("llvmPackages")
    };

    assert_eq!(
        attrs(&suggestions(&argument, &index())),
        ["llvmPackages", "llvmPackages_20"]
    );
}
