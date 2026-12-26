use super::*;
use crate::tests::{Fixture, made};

const QUESTIONS: &str = "[[question]]\nid = \"name\"\nkind = \"text\"\ntext = \"\"\n[[question]]\nid = \"port\"\nkind = \"number\"\ntext = \"\"\n[[question]]\nid = \"dirs\"\nkind = \"list\"\ntext = \"\"\n[[question]]\nid = \"key\"\nkind = \"secret\"\ntext = \"\"";

fn filled(fixture: &Fixture, text: &str, place: Place) -> Option<String> {
    let recipe = made(QUESTIONS);
    let person = (Some("alice".to_owned()), Some("/home/alice".to_owned()));

    let answers = [
        ("name", "it's ${x}"),
        ("port", "8080"),
        ("dirs", "/a\n/b c"),
        ("key", "sops:wifi.psk"),
    ]
    .map(|(id, answer)| (id, answer.to_owned()))
    .into();

    Fill::new(&recipe, &fixture.world(), &answers, &person).text(text, place)
}

#[test]
fn a_value_is_quoted_for_its_place() {
    let on = |text, place| filled(&Fixture::nixos(), text, place).unwrap();

    assert_eq!(on("{answer.name}", Place::Typed), "it's ${x}");
    assert_eq!(on("{answer.name}", Place::Nix), "\"it's \\${x}\"");
    assert_eq!(on("a.{answer.name}.b", Place::Name), "a.\"it's \\${x}\".b");
    assert_eq!(
        on("echo {answer.name}", Place::Shell),
        "echo 'it'\\''s ${x}'"
    );
    assert_eq!(on("[ {answer.port} ]", Place::Nix), "[ 8080 ]");
    assert_eq!(on("{answer.dirs}", Place::Nix), "[ \"/a\" \"/b c\" ]");
    assert_eq!(on("ls {answer.dirs}", Place::Shell), "ls /a '/b c'");
    assert_eq!(
        on("{answer.key}", Place::Nix),
        "config.sops.secrets.\"wifi.psk\".path"
    );
}

#[test]
fn other_braces_are_text() {
    let set = "{ user = {user}; home = {home}; x = ${y}; }";

    assert_eq!(
        filled(&Fixture::nixos(), set, Place::Nix).unwrap(),
        "{ user = \"alice\"; home = \"/home/alice\"; x = ${y}; }"
    );
}

#[test]
fn a_place_without_a_value_drops_the_text() {
    assert_eq!(filled(&Fixture::nixos(), "{answer.gone}", Place::Nix), None);
    assert_eq!(filled(&Fixture::nixos(), "{bus.nvidia}", Place::Nix), None);
    assert_eq!(
        filled(&Fixture::nixos(), "nano {answer.key}", Place::Shell),
        None
    );
}

#[test]
fn a_chip_is_named_in_decimal_numbers() {
    let fixture = Fixture::nixos()
        .on(None, &[])
        .with_graphics(&[(0x10de, 0xc1)]);

    assert_eq!(
        filled(&fixture, "{bus.nvidia}", Place::Typed).unwrap(),
        "PCI:193@0:0:0"
    );
}
