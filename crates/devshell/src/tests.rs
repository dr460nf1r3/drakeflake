use std::collections::BTreeSet;

use super::*;

const ADDRESS: &str = "github:NixOS/nixpkgs/nixos-unstable";

/// Without the comment and the packages, by which alone the templates differ.
fn frame(template: Template) -> String {
    let text = template.flake(ADDRESS, &[]).unwrap();
    let lines = text.lines().skip(1);

    lines
        .filter(|line| !line.trim_start().starts_with("pkgs."))
        .map(str::trim)
        .collect::<String>()
        .replace("[ ]", "[]")
}

#[test]
fn every_template_has_the_same_frame() {
    let frames: BTreeSet<String> = Template::ALL.into_iter().map(frame).collect();
    assert_eq!(frames.len(), 1, "{frames:#?}");
}

#[test]
fn every_template_names_its_nixpkgs() {
    for template in Template::ALL {
        let text = template.flake(ADDRESS, &[]).unwrap();
        assert!(text.contains(&format!("url = \"{ADDRESS}\";")), "{text}");
        assert!(!text.contains('@'), "{text}");
        assert_eq!(Template::from_name(template.as_str()), Some(template));
    }

    assert_eq!(Template::from_name("cobol"), None);
}

#[test]
fn an_address_cannot_leave_its_string() {
    let text = Template::Empty.flake("x\"; ${evil}", &[]).unwrap();
    assert!(text.contains(r#"url = "x\"; \${evil}";"#), "{text}");
}

#[test]
fn chosen_packages_join_those_of_the_template() {
    let more = ["hello".into(), "cargo".into()];
    let text = Template::Rust.flake(ADDRESS, &more).unwrap();

    assert_eq!(text.matches("pkgs.cargo").count(), 1);
    assert!(text.contains("\n                  pkgs.hello\n"), "{text}");
    assert_eq!(
        Template::Go.packages(&more).unwrap(),
        ["go", "gopls", "hello", "cargo"].map(PackageAttr::from)
    );
}

#[test]
fn the_lines_to_paste_quote_what_needs_it() {
    let lines = lines_to_paste("my shell", "x86_64-linux", &["hello".into()]);

    assert!(lines.starts_with("devShells.x86_64-linux.\"my shell\" =\n"));
    assert!(lines.contains("\n      pkgs.hello\n"), "{lines}");
}
