use super::*;
use crate::index::SearchText;

const NOTHING: [&str; 0] = [];

fn index() -> SearchIndex {
    let mut text = SearchText::new("stamp");

    for (id, detail, summary) in [
        (
            "option:services.openssh.enable",
            "true",
            "Whether to enable sshd",
        ),
        (
            "option:services.openssh.ports",
            "[ 22 ]",
            "Ports to listen on",
        ),
        (
            "option:services.openssh.settings",
            "",
            "The sshd configuration",
        ),
        (
            "home:alice:home-manager.users.alice.programs.openssh.enable",
            "false",
            "",
        ),
        ("package:openssh", "10.2", "The secure shell"),
        ("package:openssh_hpn", "10.2", "The secure shell, faster"),
        (
            "package:openssh_gssapi",
            "10.2",
            "The secure shell, tickets",
        ),
        ("package:opensshTest", "1", ""),
        ("package:dropbear", "2025", "A small server like openssh"),
        ("package:hi", "1", ""),
    ] {
        text.push(&id.parse().unwrap(), detail, summary);
    }

    text.into_index().unwrap()
}

/// In the order of KRunner.
fn found(text: &str) -> Vec<Found> {
    let mut found = find(&index(), Section::ALL.into_iter(), text);
    found.sort_by(|left, right| right.relevance.total_cmp(&left.relevance));
    found
}

fn ids(text: &str) -> Vec<String> {
    found(text).iter().map(|one| one.hit.to_string()).collect()
}

#[test]
fn the_prefix_asks_for_everything() {
    let all = ids("nix openssh");

    assert_eq!(all.first().unwrap(), "package:openssh");
    assert_eq!(all.get(1).unwrap(), "option:services.openssh.enable");
    assert_eq!(all.len(), 9, "{all:?}");
    assert_eq!(ids("Nix  hi"), ["page:history", "package:hi"]);
}

#[test]
fn the_option_prefix_leaves_out_packages_and_pages() {
    let options = ids("nixopt openssh enable");

    assert_eq!(
        options,
        [
            "option:services.openssh.enable",
            "home:alice:home-manager.users.alice.programs.openssh.enable",
        ]
    );
    assert_eq!(ids("nixopt options"), NOTHING);
}

#[test]
fn without_a_prefix_only_a_few_strong_matches_show() {
    let some = found("openssh");
    let packages = some
        .iter()
        .filter(|one| matches!(one.hit, Hit::Package(_)))
        .count();

    assert_eq!((some.len(), packages), (5, 3));
    assert!(
        some.iter()
            .all(|one| one.group == 30_i32 && one.relevance <= 0.3_f64)
    );
    assert_eq!(ids("hi"), NOTHING, "two letters are too few");
    assert_eq!(ids("sshd"), NOTHING, "a description is a weak match");
    assert_eq!(ids("nix"), NOTHING);
}

#[test]
fn pages_are_found_by_name() {
    assert_eq!(ids("nix pull"), ["page:pulls"]);
    assert_eq!(ids("generations"), ["page:generations"]);
    assert_eq!(ids("requests"), NOTHING);
}

#[test]
fn the_line_below_says_the_value_and_the_description() {
    let below = |text: &str| found(text).remove(0).subtext;

    assert_eq!(
        below("nixopt services.openssh.enable"),
        "true · Whether to enable sshd"
    );
    assert_eq!(
        below("nixopt programs.openssh"),
        "false · Home Manager of alice"
    );
    assert_eq!(below("nix openssh"), "10.2 · The secure shell");
}
