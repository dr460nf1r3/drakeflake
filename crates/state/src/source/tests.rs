use super::*;

const REV: &str = "23bf3288d87fd6d46b0f2ef6e7050b770839f5d6";

#[test]
fn an_origin_is_read_back_from_its_text() {
    let revision = format!("revision:{REV}");

    for text in [
        "pull:605218",
        "channel:nixos-unstable",
        "channel:nixos-26.11",
        &revision,
        "hardware",
    ] {
        assert_eq!(text.parse::<Origin>().unwrap().to_string(), text);
    }
}

#[test]
fn text_that_could_leave_its_place_is_refused() {
    for text in [
        "pull:-1",
        "pull:x",
        "channel:my-branch",
        "channel:nixos-\"${x}",
        "channel:nixos-../..",
        "revision:23bf328",
        "other",
        "",
    ] {
        text.parse::<Origin>().unwrap_err();
    }

    for text in ["", "/etc", "a/../b", "a//b", "a b", "a/${x}", ".git/x"] {
        assert_eq!(text.parse::<ModulePath>(), Err(BadSource::Module), "{text}");
    }

    for text in [
        "",
        "sha256-short=",
        "sha512-vaHcLEvJYSWZxA8JACbMyoInlrige/XJbC8mJBsitds=",
    ] {
        assert_eq!(text.parse::<SourceHash>(), Err(BadSource::Hash), "{text}");
    }

    REV.to_uppercase().parse::<Commit>().unwrap_err();
}

#[test]
fn a_note_stays_on_one_short_line() {
    let note = PinnedPackage::new(Origin::Pull(1), &format!(" fix\n{}", "x".repeat(500))).note;

    assert!(note.starts_with("fixx"));
    assert_eq!(note.chars().count(), MAX_NOTE);
}

#[test]
fn a_tag_and_a_version_cannot_leave_their_place() {
    for text in ["v1.0", "release/1.0", "pkg@1.0", "1.0+git"] {
        assert_eq!(text.parse::<Tag>().unwrap().as_str(), text);
    }

    for text in [
        "", "-x", ".x", "/x", "x/", "a//b", "a/../b", "a..b", "${x}", "a\"b", "a b", "a\nb", "a?b",
        "a#b", "a%2f",
    ] {
        assert_eq!(text.parse::<Tag>(), Err(BadSource::Tag), "{text}");
        assert_eq!(text.parse::<Version>(), Err(BadSource::Version), "{text}");
    }

    assert_eq!("v1.0".parse::<Version>(), Err(BadSource::Version));
    assert_eq!("1.0-rc1".parse::<Version>().unwrap().as_str(), "1.0-rc1");
}
