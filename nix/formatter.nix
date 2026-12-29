{
  pkgs,
  treefmt-nix,
  rustToolchain,
}:
treefmt-nix.lib.evalModule pkgs {
  projectRootFile = "flake.nix";
  programs = {
    actionlint.enable = true;
    deadnix.enable = true;
    nixfmt.enable = true;
    prettier.enable = true;
    qmlformat = {
      enable = true;
      package = pkgs.qt6.qtdeclarative;
      includes = [
        "*.qml"
        "src/qml/**/*.js"
      ];
    };
    rustfmt = {
      enable = true;
      package = rustToolchain;
    };
    shellcheck.enable = true;
    shfmt.enable = true;
    statix.enable = true;
  };
  settings = {
    global.excludes = [
      "target/**"
      "*.lock"
      "docs/site/pnpm-lock.yaml"
      "crates/flake/src/expr/*.nix"
    ];
    formatter = {
      shellcheck.excludes = [ ".envrc" ];
      # statix drops brackets together with the comment in them, and the self-test edits both.
      statix.excludes = [
        "tests/fixtures/hmflake/values.nix"
        "tests/fixtures/testflake/values.nix"
      ];
      qmlformat.options = [
        "--group-attributes-together"
        "--objects-spacing"
        "--functions-spacing"
      ];
      # QML JavaScript uses `.pragma library` and `.import` lines, which prettier
      # cannot parse as plain JS, so qmlformat takes it.
      prettier.excludes = [
        "src/qml/**/*.js"
        "i18n/*.ts"
        # Written by sops, and tests read them as it leaves them.
        "crates/sops/tests/files/*"
        "tests/fixtures/hmflake/secrets/*"
        "tests/fixtures/homeflake/secrets/*"
        "tests/fixtures/sops/*"
        # Written by scripts/record-models.sh, and a test compares the text.
        "tests/recorded/*"
      ];
    };
  };
}
