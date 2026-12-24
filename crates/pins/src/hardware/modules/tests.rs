use super::*;

#[test]
fn only_plain_imports_are_modules() {
    let text = r#"
        nixosModules = let import = path: path; in {
          lenovo-thinkpad-t480 = import ./lenovo/thinkpad/t480;
          "olimex-teres_i" = import ./olimex/teres_i;
          old-name = deprecated "2099" "old-name" (import ./old);
          gone = throw "gone";
          escape = import ./../../etc;
          code = import ./a/${b};
          nixosTests = import ./tests/nixos-tests.nix {
    "#;

    let found: Vec<(String, String)> = modules(text)
        .into_iter()
        .map(|module| (module.name, module.path.into()))
        .collect();

    assert_eq!(
        found,
        [
            ("lenovo-thinkpad-t480", "lenovo/thinkpad/t480"),
            ("olimex-teres_i", "olimex/teres_i"),
        ]
        .map(|(name, path)| (name.to_owned(), path.to_owned()))
    );
}
