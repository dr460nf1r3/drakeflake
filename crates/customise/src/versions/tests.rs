use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;

fn tag(name: &str) -> Tag {
    name.parse().unwrap()
}

fn listed(names: &[&str], pattern: Option<&TagPattern>) -> Result<Vec<String>, SourceError> {
    let commit = "a".repeat(40);
    let answer = names
        .iter()
        .map(|name| format!("{commit}\trefs/tags/{name}\n"))
        .collect::<Vec<_>>()
        .concat();

    let (runner, exec) = ScriptedRunner::answering(vec![Ok(success(&answer))]);
    let found = find_versions(&exec, &"owner/tool".parse().unwrap(), pattern);
    assert!(runner.calls()[0].has_arg("https://github.com/owner/tool"));

    Ok(found?
        .iter()
        .map(|found| format!("{}={}", found.tag.as_str(), found.version.as_str()))
        .collect())
}

#[test]
fn the_pattern_comes_from_the_present_tag() {
    for (present, version, other, expected) in [
        ("v1.2", "1.2", "v1.10.1", Some("1.10.1")),
        ("curl-8_22_0", "8.22.0", "curl-8_23_0", Some("8.23.0")),
        ("release-1-2-final", "1.2", "release-1-3-final", Some("1.3")),
        ("v1.2", "1.2", "nightly", None),
        ("v1.2", "1.2", "1.3", None),
    ] {
        let pattern = TagPattern::of(&tag(present), version).unwrap();
        let found = pattern.version(&tag(other));
        assert_eq!(found.as_ref().map(Version::as_str), expected, "{other}");
    }

    assert_eq!(TagPattern::of(&tag("stable"), "1.2"), None);
    assert_eq!(TagPattern::of(&tag("v1"), ""), None);
}

#[test]
fn the_newest_version_comes_first() {
    let pattern = TagPattern::of(&tag("v3.7"), "3.7");
    let found = listed(
        &[
            "v3.7",
            "v3.10",
            "v3.7c",
            "v3.7^{}",
            "v3.10-rc1",
            "v3.7.1",
            "nightly",
            "v3.9",
            "x3.11",
        ],
        pattern.as_ref(),
    );

    assert_eq!(
        found.unwrap(),
        [
            "v3.10=3.10",
            "v3.10-rc1=3.10-rc1",
            "v3.9=3.9",
            "v3.7.1=3.7.1",
            "v3.7c=3.7c",
            "v3.7=3.7",
        ]
    );
}

#[test]
fn a_hostile_tag_is_left_out() {
    let hostile = ["v1.0${x}", "v1.1\"", "v1.2/../x", "-v1.3", "v1.4;id"];

    assert!(matches!(
        listed(&hostile, None),
        Err(SourceError::NoVersions(_))
    ));
    assert_eq!(listed(&["v1.5"], None).unwrap(), ["v1.5=1.5"]);
}
