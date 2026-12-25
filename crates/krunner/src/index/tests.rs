use super::*;

const NOTHING: [&str; 0] = [];

fn index(entries: &[(&str, &str, &str)]) -> SearchIndex {
    let mut text = SearchText::new("stamp");

    for (id, detail, summary) in entries {
        text.push(&id.parse().unwrap(), detail, summary);
    }

    text.into_index().unwrap()
}

fn titles(index: &SearchIndex, kind: Kind, words: &str, strength: Strength) -> Vec<String> {
    index
        .search(kind, words, strength)
        .map(|entry| entry.title.to_owned())
        .collect()
}

#[test]
fn an_entry_is_read_back_without_control_characters() {
    let index = index(&[(
        "home:alice:home-manager.users.alice.programs.git.extraConfig",
        "{\n  a = 1;\n}",
        "Größe\u{1b}[31m of\tthe \u{7}file",
    )]);

    assert_eq!(index.stamp(), "stamp");
    assert_eq!(
        index
            .search(Kind::Option, "GIT", Strength::Any)
            .collect::<Vec<_>>(),
        [Entry {
            id: "home:alice:home-manager.users.alice.programs.git.extraConfig",
            title: "programs.git.extraConfig",
            detail: "{ a = 1; }",
            summary: "Größe [31m of the file",
        }]
    );
}

#[test]
fn the_exact_name_comes_first_and_the_description_last() {
    let index = index(&[
        ("package:firefox-bin", "1", "Browser"),
        ("package:profanity", "1", "Not the firefox you want"),
        ("package:firefox", "1", "Browser"),
        ("option:programs.firefox.enable", "", ""),
    ]);

    assert_eq!(
        titles(&index, Kind::Package, "firefox", Strength::Any),
        ["firefox", "firefox-bin", "profanity"]
    );
}

#[test]
fn a_strong_match_is_the_start_of_a_package_or_a_part_of_an_option() {
    let index = index(&[
        ("package:firefox", "", ""),
        ("package:python3Packages.firefox-tools", "", ""),
        ("package:wrapFirefox", "", "firefox"),
        ("option:programs.firefox.enable", "", ""),
        ("option:programs.firefoxpwa.enable", "", ""),
    ]);

    let strong = |kind, words| titles(&index, kind, words, Strength::Strong);

    assert_eq!(
        strong(Kind::Package, "firefox"),
        ["firefox", "python3Packages.firefox-tools"]
    );
    assert_eq!(strong(Kind::Option, "firefox"), ["programs.firefox.enable"]);
    assert_eq!(
        strong(Kind::Option, "programs.firefoxp"),
        ["programs.firefoxpwa.enable"]
    );
    assert_eq!(strong(Kind::Option, "fire"), NOTHING);
}

#[test]
fn another_version_is_not_read_and_a_cut_line_is_skipped() {
    assert!(SearchIndex::parse(String::new()).is_none());
    assert!(SearchIndex::parse("drakeflake-krunner 2 stamp\n".to_owned()).is_none());

    let cut = format!("{HEADER}stamp\npackage:firefox\t1");
    assert!(SearchIndex::parse(cut).unwrap().is_empty());
}

#[test]
fn a_long_text_is_cut_between_characters() {
    assert_eq!(one_line("äöüä", 3), "äöü…");
    assert_eq!(one_line("äöü", 3), "äöü");
}
