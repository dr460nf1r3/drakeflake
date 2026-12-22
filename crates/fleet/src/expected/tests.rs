use super::*;
use crate::testing::path;

const RUNNING: &str = "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-nixos-system-alpha";
const OTHER: &str = "/nix/store/1d4icczsczk1b0rszwn0sgin5qkl3hjm-nixos-system-alpha";

#[test]
fn the_same_path_is_in_sync() {
    let expected = Expected::from_path(RUNNING);

    assert_eq!(expected.compare(Some(&path(RUNNING))), InSync::Yes);
}

#[test]
fn another_path_is_out_of_sync() {
    let expected = Expected::from_path(RUNNING);

    assert_eq!(expected.compare(Some(&path(OTHER))), InSync::No);
}

#[test]
fn an_unchecked_node_is_unknown() {
    assert_eq!(Expected::from_path(RUNNING).compare(None), InSync::Unknown);
}

#[test]
fn a_broken_node_stays_broken_whatever_it_runs() {
    let broken = Expected::Broken(Some("delta has no system yet".to_owned()));

    assert_eq!(broken.compare(Some(&path(RUNNING))), InSync::Broken);
    assert_eq!(broken.compare(None), InSync::Broken);
}

#[test]
fn hostile_output_is_not_a_system() {
    let Expected::Broken(Some(message)) = Expected::from_path("/nix/store/x; rm -rf /") else {
        panic!("a bad path was taken as a system");
    };

    assert!(message.contains("no store path"));
}

#[test]
fn the_result_survives_the_cache() {
    let expected = vec![
        Expected::from_path(RUNNING),
        Expected::Broken(None),
        Expected::Broken(Some("error".to_owned())),
    ];

    let text = serde_json::to_string(&expected).unwrap();
    let read: Vec<Expected> = serde_json::from_str(&text).unwrap();

    assert_eq!(read, expected);
}

#[test]
fn a_cached_path_is_checked_again() {
    let read = serde_json::from_str::<Expected>(r#"{"system":"/tmp/evil"}"#);

    read.unwrap_err();
}
