use super::*;

const FFMPEG: &str = r#"{
  lib,
  # The compiler.
  # Not for everyone.
  nasm,

  hash ? "", # of the source
  variant ? "small",
  jobs ? 4,
  withAlsa ? withHeadless && isLinux, # Alsa support
  /* Encodes AV1. */
  withAom ? true,
  scripts ? [ ],
  extra ? [ x ],
  alsa-lib,
  libaom ? null,
}:
let
  inner = { withAom ? false }: withAom;
in
assert lib.elem variant [ "small" "full" ];
assert lib.assertOneOf "mode" mode [ null "fast" ];
{
  buildInputs = lib.optionals withAlsa [ alsa-lib ] ++ lib.optional withAom libaom;
}
"#;

#[test]
fn a_formal_has_its_default_and_its_comment() {
    let source = Source::read(FFMPEG);
    let formal = |name: &str, line| source.formal(name, line).unwrap();

    assert_eq!(formal("nasm", 5).note, "The compiler. Not for everyone.");
    assert_eq!(formal("nasm", 5).default, None);
    assert_eq!(formal("hash", 7).note, "of the source");
    assert_eq!(
        formal("variant", 8).literal,
        Some(NixValue::Str("small".to_owned()))
    );
    assert_eq!(formal("variant", 8).note, "");
    assert_eq!(formal("jobs", 9).literal, Some(NixValue::Int(4)));

    let alsa = formal("withAlsa", 10);
    assert_eq!(alsa.literal, None);
    assert_eq!(alsa.default.as_deref(), Some("withHeadless && isLinux"));
    assert_eq!(alsa.note, "Alsa support");

    assert_eq!(formal("withAom", 12).note, "Encodes AV1.");
    assert_eq!(
        formal("scripts", 13).literal,
        Some(NixValue::List(Vec::new()))
    );
    assert_eq!(formal("extra", 14).literal, None);
    assert_eq!(formal("libaom", 16).literal, Some(NixValue::Null));
}

#[test]
fn functions_in_one_file_are_told_apart_by_the_line() {
    let source = Source::read(FFMPEG);

    assert_eq!(
        source.formal("withAom", 12).unwrap().literal,
        Some(NixValue::Bool(true))
    );
    assert_eq!(
        source.formal("withAom", 19).unwrap().literal,
        Some(NixValue::Bool(false))
    );
    assert_eq!(source.formal("withAom", 1), None);
}

#[test]
fn a_switch_knows_what_it_turns_on() {
    let source = Source::read(FFMPEG);

    assert!(source.used_with("withAlsa").eq(["alsa-lib"]));
    assert!(source.used_with("withAom").eq(["libaom"]));
    assert_eq!(source.choices("variant"), ["small", "full"]);
    assert_eq!(source.choices("mode"), ["fast"]);
}

#[test]
fn text_that_is_no_nix_gives_nothing() {
    let source = Source::read("{ a ? , b");
    assert_eq!(source.formal("c", 1), None);
}
