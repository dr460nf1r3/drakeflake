use std::fs;

use drakeflake_devshell::Template;

use super::*;

/// With the nixpkgs of the checkout, which every package name of a template has to be in.
#[test]
#[ignore = "downloads nixpkgs"]
fn every_template_evaluates() {
    let lock = lock::read_lock(std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/testflake"
    )))
    .unwrap();

    let nixpkgs = lock::SharedNixpkgs::of(&lock).unwrap();

    for template in Template::ALL {
        let dir = tempfile::tempdir().unwrap();
        let text = template.flake(&nixpkgs.locked, &[]).unwrap();
        fs::write(dir.path().join("flake.nix"), text).unwrap();

        let found = read_shells(&nix(), dir.path()).unwrap();
        let [shell] = found.shells.as_slice() else {
            panic!("{template:?}: {found:?}")
        };

        let facts = shell.facts.as_ref().unwrap();
        assert_eq!(
            facts.packages.len(),
            template.packages(&[]).unwrap().len(),
            "{template:?}: {facts:?}"
        );

        let installable = shell_installable(&shell.name).unwrap();
        check_shell(&nix(), dir.path(), &installable).unwrap();
    }
}
