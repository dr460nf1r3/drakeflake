use super::*;
use crate::tests::{Fixture, made};

const KEY: &str =
    "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl a";

fn found(parts: &str, answer: &str) -> Option<Problem> {
    let recipe = made(&format!("[[question]]\nid = \"it\"\ntext = \"\"\n{parts}"));

    let mut fixture = Fixture::nixos();
    fixture.secrets = vec!["wifi".to_owned()];
    problem(&recipe.questions[0], answer, &fixture.world())
}

#[test]
fn an_empty_answer_is_only_fine_when_it_is_optional() {
    assert_eq!(found("kind = \"text\"", ""), Some(Problem::Empty));
    assert_eq!(found("kind = \"text\"\noptional = true", ""), None);
}

#[test]
fn a_number_stays_between_its_limits() {
    let port = |answer| found("kind = \"number\"\nmin = 1\nmax = 65535", answer);

    assert_eq!(port("8080"), None);
    assert_eq!(port("0"), Some(Problem::OutOfRange));
    assert_eq!(port("70000"), Some(Problem::OutOfRange));
    assert_eq!(port("http"), Some(Problem::NotANumber));
}

#[test]
fn a_private_key_is_never_taken() {
    let key = |answer| found("kind = \"text\"\ncheck = \"ssh-key\"", answer);

    assert_eq!(key(KEY), None);
    assert_eq!(
        key("-----BEGIN OPENSSH PRIVATE KEY-----\nabc"),
        Some(Problem::PrivateKey)
    );
    assert_eq!(key("ssh-ed25519 hello"), Some(Problem::NotAPublicKey));
    assert_eq!(key("hello"), Some(Problem::NotAPublicKey));
    assert_eq!(key(&format!("{KEY}\n{KEY}")), Some(Problem::SeveralLines));
}

#[test]
fn every_line_of_a_list_is_checked() {
    let folders = |answer| found("kind = \"list\"\ncheck = \"path\"", answer);

    assert_eq!(folders("/home\n/etc"), None);
    assert_eq!(folders("/home\netc"), Some(Problem::NotAPath));
    assert_eq!(folders("/home/../etc"), Some(Problem::NotAPath));
}

#[test]
fn a_secret_stays_out_of_the_flake() {
    let secret = |answer| found("kind = \"secret\"", answer);

    assert_eq!(secret("/var/lib/wifi"), None);
    assert_eq!(secret("sops:wifi"), None);
    assert_eq!(secret("sops:mail"), Some(Problem::NoSuchSecret));
    assert_eq!(secret("hunter2"), Some(Problem::NotAPath));
    assert_eq!(secret("/etc/nixos/wifi"), Some(Problem::ReadableByAll));
    assert_eq!(secret("/nix/store/wifi"), Some(Problem::ReadableByAll));
}

#[test]
fn names_have_their_form() {
    let is_fine = |check: &str, answer| {
        found(&format!("kind = \"text\"\ncheck = \"{check}\""), answer).is_none()
    };

    assert!(is_fine("domain", "cloud.example.org"));
    assert!(!is_fine("domain", "https://example.org"));
    assert!(!is_fine("domain", "a..b"));
    assert!(is_fine("email", "me@example.org"));
    assert!(!is_fine("email", "example.org"));
    assert!(is_fine("word", "my-share_1"));
    assert!(!is_fine("word", "my share"));
    assert!(is_fine("time", "02:30"));
    assert!(!is_fine("time", "24:00"));
    assert!(!is_fine("time", "2:30"));
}

#[test]
fn a_list_loses_its_empty_lines() {
    assert_eq!(tidy(QuestionKind::List, " /a \n\n/b\n"), "/a\n/b");
    assert_eq!(tidy(QuestionKind::Text, " a b "), "a b");
}
