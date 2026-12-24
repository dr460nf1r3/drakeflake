use serde_json::json;

use super::*;

const NONE: Settings = Settings {
    outputs: false,
    derivations: false,
};

fn store(settings: Settings) -> Store {
    let info = |size: u64, references: &[&str], deriver: Option<&str>| json!({ "narSize": size, "references": references, "deriver": deriver });

    let answer = json!({
        "/nix/store/a-app": info(1, &["/nix/store/a-app", "/nix/store/l-lib"], Some("/nix/store/a-app.drv")),
        "/nix/store/b-app": info(10, &["/nix/store/l-lib"], None),
        "/nix/store/l-lib": info(100, &[], None),
        "/nix/store/o-old": info(1000, &["/nix/store/l-lib"], None),
        "/nix/store/a-app.drv": info(10000, &[], None),
        "/nix/store/gone": null,
    });

    Store::parse(&answer.to_string(), settings).unwrap()
}

#[test]
fn only_what_no_other_holder_needs_counts_for_a_holder() {
    let alone = store(NONE).alone(&[
        vec!["/nix/store/a-app"],
        vec!["/nix/store/b-app"],
        vec!["/nix/store/b-app", "/nix/store/not-there"],
        vec!["/nix/store/o-old"],
    ]);

    assert_eq!(alone, [1, 0, 0, 1000]);
}

#[test]
fn a_kept_derivation_is_only_unused_when_nix_may_delete_it() {
    let app = || core::iter::once("/nix/store/a-app");
    assert_eq!(store(NONE).unused(app()), 11010);

    let derivations = Settings {
        derivations: true,
        ..NONE
    };

    assert_eq!(store(derivations).unused(app()), 1010);
}

#[test]
fn the_settings_of_nix_are_read_and_default_like_nix() {
    assert_eq!(
        Settings::parse("keep-derivations = false\nkeep-outputs = true\n"),
        Settings {
            outputs: true,
            derivations: false
        }
    );
    assert_eq!(
        Settings::parse("cores = 4"),
        Settings {
            outputs: false,
            derivations: true
        }
    );
}

#[test]
fn the_outputs_are_read_from_the_start_of_a_derivation() {
    let text = r#"Derive([("dev","/nix/store/d-dev","",""),("out","/nix/store/o-out","","")],[("/nix/store/i-in.drv",["out"])],"#;
    assert_eq!(output_paths(text), ["/nix/store/d-dev", "/nix/store/o-out"]);
    assert_eq!(
        output_paths(r#"Derive([("out","","r:sha256","")],[("/nix/store/i.drv""#),
        Vec::<String>::new()
    );
}
