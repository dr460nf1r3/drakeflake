use serde_json::json;

use super::*;

const SOURCE: &str = r#"{
  lib,
  stdenv,
  fetchurl,
  openssl,
  withTls ? true, # Encrypts
  withGui ? stdenv.isLinux,
  gtk3 ? null,
  mode ? "small",
  jobs ? 4,
  plugins ? [ ],
  hook ? (x: x),
  withdrawn,
}:
assert lib.elem mode [ "small" "full" ];
{
  buildInputs = lib.optional withTls openssl ++ lib.optionals withGui [ gtk3 ];
}
"#;

fn facts(changes: &Value) -> PackageFacts {
    let at = |line: usize| json!(["/p.nix", line, 3_u8]);
    let plain = |line: usize| json!({"given": {}, "at": at(line)});

    let mut facts = json!({
        "arguments": {
            "lib": {"given": {"kind": "set"}, "at": at(2)},
            "stdenv": {"given": {"kind": "package", "name": "stdenv"}, "at": at(3)},
            "fetchurl": {"given": {"kind": "function"}, "at": at(4)},
            "openssl": {"given": {"kind": "package", "name": "openssl", "version": "3.6"}, "at": at(5)},
            "withTls": plain(6),
            "withGui": plain(7),
            "gtk3": plain(8),
            "mode": plain(9),
            "jobs": plain(10),
            "plugins": plain(11),
            "hook": plain(12),
            "withdrawn": {"given": {"kind": "strange"}, "at": null},
        },
        "source": {"given": false, "readOnly": false, "special": false},
        "top": true, "version": "1.0", "unwrapped": null,
        "sources": {"/p.nix": SOURCE},
        "attributes": true, "tools": ["meson", null], "configures": null, "tests": null,
    });

    facts
        .as_object_mut()
        .unwrap()
        .extend(changes.as_object().unwrap().clone());
    serde_json::from_value(facts).unwrap()
}

fn package(changes: &Value) -> Package {
    Package::new("tool".into(), facts(changes))
}

#[test]
fn switches_come_first_and_then_packages() {
    let package = package(&json!({}));
    let names: Vec<_> = package
        .arguments
        .iter()
        .map(|argument| (argument.name.as_str(), argument.kind))
        .collect();

    assert_eq!(
        names,
        [
            ("withGui", Kind::Switch),
            ("withTls", Kind::Switch),
            ("gtk3", Kind::Package),
            ("openssl", Kind::Package),
            ("mode", Kind::Text),
            ("jobs", Kind::Number),
            ("plugins", Kind::List),
            ("fetchurl", Kind::Other),
            ("hook", Kind::Other),
            ("lib", Kind::Other),
            ("stdenv", Kind::Other),
            ("withdrawn", Kind::Other),
        ]
    );
}

#[test]
fn a_switch_without_a_plain_default_is_a_guess_with_its_expression() {
    let package = package(&json!({}));
    let gui = package.argument("withGui").unwrap();
    let tls = package.argument("withTls").unwrap();

    assert!(gui.guessed && gui.computed);
    assert_eq!(gui.current, "stdenv.isLinux");
    assert!(!tls.guessed && !tls.computed);
    assert_eq!(
        (tls.current.as_str(), tls.note.as_str()),
        ("true", "Encrypts")
    );
}

#[test]
fn a_switch_and_its_package_know_each_other() {
    let package = package(&json!({}));
    let openssl = package.argument("openssl").unwrap();

    assert_eq!(package.argument("withTls").unwrap().related, ["openssl"]);
    assert_eq!(openssl.related, ["withTls"]);
    assert_eq!(openssl.current, "openssl 3.6");
    assert!(openssl.nullable);
    assert!(package.argument("gtk3").unwrap().nullable);
    assert_eq!(package.argument("mode").unwrap().choices, ["small", "full"]);
}

#[test]
fn only_the_flags_of_the_used_build_system_are_offered() {
    let flags = |changes: &Value| package(changes).extras.first().copied();

    assert_eq!(flags(&json!({})), Some(Extra::MesonFlags));
    assert_eq!(flags(&json!({"tools": ["cmake"]})), Some(Extra::CmakeFlags));
    assert_eq!(flags(&json!({"tools": null})), Some(Extra::ConfigureFlags));
    assert_eq!(
        flags(&json!({"tools": [], "configures": false})),
        Some(Extra::CompilerFlags)
    );
    assert_eq!(flags(&json!({"unwrapped": "tool-unwrapped"})), None);
}

#[test]
fn an_overlay_needs_a_top_level_package_and_open_pkgs() {
    let overlay = |changes: &Value| package(changes).overlay;
    let given = json!({"source": {"given": true, "readOnly": false, "special": false}});
    let special = json!({"source": {"given": false, "readOnly": false, "special": true}});

    assert_eq!(overlay(&given), OverlayUse::Works);
    assert_eq!(overlay(&special), OverlayUse::Refused);
    assert_eq!(overlay(&json!({"top": false})), OverlayUse::PartOfSet);
}
