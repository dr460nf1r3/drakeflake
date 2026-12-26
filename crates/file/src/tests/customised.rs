mod source;

use drakeflake_config::{LayoutConfig, LayoutMode};
use drakeflake_exec::Context;
use drakeflake_state::{
    Argument, CustomScope, Customisation, Extra, InputMode, ManagedOption, ManagedState, Patch,
    Priority,
};

use super::require_nix_instantiate;
use crate::*;

fn patch(name: &str, text: &str) -> Patch {
    Patch {
        name: name.parse().unwrap(),
        text: text.to_owned(),
    }
}

fn with(arguments: &[(&str, Argument)]) -> Customisation {
    Customisation {
        arguments: arguments
            .iter()
            .map(|(name, argument)| (name.parse().unwrap(), argument.clone()))
            .collect(),
        ..Customisation::default()
    }
}

fn state(attr: &str, custom: Customisation) -> ManagedState {
    ManagedState {
        customised: [(attr.into(), custom)].into(),
        ..ManagedState::default()
    }
}

#[test]
fn every_kind_of_argument_becomes_nix() {
    let mut custom = with(&[
        ("a", Argument::Switch(false)),
        ("b", Argument::Number(-3)),
        ("c", Argument::Text("${x}".to_owned())),
        ("d", Argument::Texts(vec!["--no x".to_owned()])),
        ("e", Argument::Package("libressl".into())),
        ("f", Argument::Packages(vec!["mpvScripts.mpris".into()])),
        ("g", Argument::Nothing),
        ("h", Argument::Expression("old: old # why".to_owned())),
    ]);

    custom
        .extras
        .insert(Extra::BuildInputs, vec!["zlib".to_owned()]);
    custom
        .extras
        .insert(Extra::CompilerFlags, vec!["-O3".to_owned()]);
    custom.skip_tests = true;

    let text = customised("pkgs.hello", &custom, PatchText::Empty, "").unwrap();

    for wanted in [
        "(pkgs.hello.override {",
        "  a = false;",
        "  b = -3;",
        r#"  c = "\${x}";"#,
        r#"  d = [ "--no x" ];"#,
        "  e = pkgs.libressl;",
        "  f = [ pkgs.mpvScripts.mpris ];",
        "  g = null;",
        "  h = (\nold: old # why\n);",
        "buildInputs = (old.buildInputs or [ ]) ++ [ pkgs.zlib ];",
        "doCheck = false;",
        r#"[ (old.env.NIX_CFLAGS_COMPILE or "") ] ++ [ "-O3" ]"#,
    ] {
        assert!(text.contains(wanted), "no {wanted:?} in {text}");
    }

    require_nix_instantiate();
    drakeflake_validate::parse_expression(&text).unwrap();
}

#[test]
fn a_customised_package_replaces_the_one_of_nixpkgs() {
    let mut state = state("ffmpeg", with(&[("withX", Argument::Switch(true))]));
    state.packages.insert("vim".into());
    let text = state.render().unwrap();

    assert!(text.contains("ffmpeg = pkgs.ffmpeg.override {"), "{text}");
    assert!(
        text.contains("[ pkgs.vim (lib.hiPrio customised.ffmpeg) ]"),
        "{text}"
    );
    assert!(!text.contains("overlays"), "{text}");

    require_nix_instantiate();
    check_syntax(&Context::system(), &text).unwrap();
    assert_eq!(ManagedState::parse(&text).unwrap(), Some(state));
}

#[test]
fn a_user_gets_the_customised_package_too() {
    let custom = Customisation {
        patches: vec![patch("fix.patch", "-a\n+b\n")],
        ..Customisation::default()
    };

    let mut state = state("ffmpeg", custom);
    let packages = || [("alice".into(), ["ffmpeg".into(), "vim".into()].into())].into();
    state.home_packages = packages();
    state.user_packages = packages();
    let inner = ManagedState {
        home_packages: packages(),
        ..ManagedState::default()
    };

    state
        .specialisations
        .insert("gaming".parse().unwrap(), inner);

    let single = state.render().unwrap();
    let list = "[ (lib.hiPrio customised.ffmpeg) pkgs.vim ];";
    assert_eq!(single.matches(list).count(), 3, "{single}");
    assert_eq!(single.matches("customised = {").count(), 1, "{single}");

    require_nix_instantiate();
    check_syntax(&Context::system(), &single).unwrap();

    let areas = LayoutConfig {
        mode: LayoutMode::Area,
        rules: Vec::new(),
    };

    let split = state.render_layout(&areas, Some("drakeflake")).unwrap();

    for (file, root) in [
        ("drakeflake/home-manager/alice/home.nix", "./../../"),
        ("drakeflake/users.nix", "./"),
    ] {
        let part = split
            .parts
            .iter()
            .find(|part| part.path.to_str() == Some(file))
            .unwrap();

        assert!(part.text.contains(list), "{}", part.text);
        assert!(
            part.text
                .contains(&format!("(import {root}patches/ffmpeg/fix.patch.nix)")),
            "{}",
            part.text
        );
        check_syntax(&Context::system(), &part.text).unwrap();
    }
}

#[test]
fn an_overlay_next_to_overlays_that_replace_it_is_refused() {
    let custom = Customisation {
        scope: CustomScope::Overlay,
        skip_tests: true,
        ..Customisation::default()
    };

    let overlays = |priority| ManagedState {
        options: [(
            OVERLAYS_PATH.into(),
            ManagedOption {
                mode: InputMode::Expression,
                priority,
                ..ManagedOption::typed("list of (nixpkgs overlay)", "[ ]")
            },
        )]
        .into(),
        ..ManagedState::default()
    };

    let mut merged = overlays(None);
    merged.customised = state("curl", custom.clone()).customised;
    merged.render().unwrap();

    let mut replaced = overlays(Some(Priority::Replace));
    replaced.customised.clone_from(&merged.customised);

    let mut inside = state("curl", custom);
    inside
        .specialisations
        .insert("gaming".parse().unwrap(), overlays(Some(Priority::Replace)));

    for state in [replaced, inside] {
        let errors = state.render().unwrap_err();
        let text = errors[0].to_string();
        assert!(
            text.contains("nixpkgs.overlays") && text.contains("curl"),
            "{text}"
        );
    }
}

#[test]
fn an_overlay_keeps_the_package_it_changes() {
    let custom = Customisation {
        scope: CustomScope::Overlay,
        ..with(&[("openssl", Argument::Package("libressl".into()))])
    };

    let text = state("curl", custom.clone()).render().unwrap();

    assert!(text.contains("(pkgs: prev: {"), "{text}");
    assert!(
        text.contains("drakeflakeUnchanged = { inherit (prev) curl; };"),
        "{text}"
    );
    assert!(text.contains("curl = prev.curl.override {"), "{text}");
    assert!(!text.contains("systemPackages"), "{text}");

    require_nix_instantiate();
    check_syntax(&Context::system(), &text).unwrap();

    let errors = state("kdePackages.kate", custom).render().unwrap_err();
    assert!(matches!(
        errors[..],
        [FileError::Customised(CustomisedError::OverlayOfSet(_))]
    ));
}

#[test]
fn a_patch_is_a_generated_file_that_every_layout_finds() {
    let custom = Customisation {
        patches: vec![patch("fix.patch", "-a\n+${b}\n")],
        ..Customisation::default()
    };

    let nested = LayoutConfig {
        mode: LayoutMode::Area,
        rules: LayoutConfig::parse_rules("environment = apps/list.nix").unwrap(),
    };

    let single = LayoutConfig {
        mode: LayoutMode::Single,
        rules: Vec::new(),
    };

    let areas = LayoutConfig::default();
    let parts = Some("drakeflake");

    for (layout, folder, import) in [
        (&single, parts, "./drakeflake/patches/hello/fix.patch.nix"),
        (&single, None, "./patches/hello/fix.patch.nix"),
        (&areas, parts, "./patches/hello/fix.patch.nix"),
        (&nested, parts, "./../patches/hello/fix.patch.nix"),
    ] {
        let rendered = state("hello", custom.clone())
            .render_layout(layout, folder)
            .unwrap();

        let path = folder.map_or_else(String::new, |folder| format!("{folder}/"))
            + "patches/hello/fix.patch.nix";

        let file = rendered
            .parts
            .iter()
            .find(|part| part.path.to_str() == Some(path.as_str()))
            .unwrap();

        assert!(
            file.text.ends_with("\"-a\\n+\\${b}\\n\"\n"),
            "{}",
            file.text
        );
        assert!(
            !rendered.entry.contains("    ./drakeflake/patches"),
            "a patch is no module"
        );
        assert!(
            rendered
                .entry
                .contains(&format!("drakeflake-files: [\"{path}\""))
        );

        let all: String = rendered
            .parts
            .iter()
            .map(|part| part.text.as_str())
            .collect();

        assert!((all + &rendered.entry).contains(&format!("(import {import})")));

        require_nix_instantiate();
        check_syntax(&Context::system(), &file.text).unwrap();
    }
}

#[test]
fn a_bad_value_names_its_argument() {
    let bad = state(
        "hello",
        with(&[("x", Argument::Expression("1; y = 2".to_owned()))]),
    );

    let errors = bad.render().unwrap_err();
    assert!(
        errors[0].to_string().starts_with("argument x: "),
        "{errors:?}"
    );
}
