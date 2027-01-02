# Toolchain, lints and CI

## Flake checks

- `formatting` (treefmt, must change nothing), `clippy`, `tests` (nextest),
  `file-size`, `lint`, `cargo-deny` (offline), `qml-lint` (qmllint, zero
  warnings) and `qml-test` (qmltestrunner over `tests/tst_*.qml`).
- Formatters live in `nix/formatter.nix`. The Nix templates in
  `crates/flake/src/expr` are excluded from formatting.
- `qmlformat` also formats `src/qml/**/*.js`. It breaks a rest parameter
  (`text, ...values` loses its comma), so use `arguments` or an array there.
- The sandbox has no system QML, so qmllint uses `kirigami.unwrapped`.

## CI

- `selftest` runs all five suites against `.#default`. It needs `nix` and
  network, and uploads screenshots and logs.
- `rust-tests`, `qml-tests` and `selftest` publish JUnit. `selftest` builds its
  report with `scripts/selftest-junit.sh`.
- `coverage` runs `scripts/coverage.sh` and never fails on test failures.
- `cache` uploads the package to the Gradient cache `dr460nf1r3` after every green
  push to `main`. It uploads only the runtime paths that cache.nixos.org did not
  sign, with the secret `GRADIENT_TOKEN`. Gradient does not build this flake,
  because it stores every source and build dependency of what it builds.
- Live tests stay out of CI.
- `renovate.json` lets Renovate open at most four pull requests a week: GitHub
  Actions and the npm packages of `docs/site`, `Cargo.lock`, `flake.lock`, and breaking updates. The first
  two merge themselves once every check of `ci.yml` and `docs.yml` is green. The
  other two wait for a review. The top-level `automerge` switches this off. Check
  an edit with
  `nix shell nixpkgs#renovate -c renovate-config-validator --strict renovate.json`.

## Toolchain and Cargo

- Versions live in `[workspace.dependencies]`. `rust-version` is 1.92.
- One pinned nightly (`nix/rust-toolchain.nix`) serves the dev shell, checks,
  formatter and package. `nix flake update rust-overlay` moves it.
- Nothing builds on stable, so the minimum version is unchecked.
- No `panic = "abort"`, since the app catches panics. Release builds use fat LTO.
- `cargo deny check` needs network for advisories, so run it in the dev shell.

## Lints

- Clippy's pedantic, nursery and cargo groups are denied. Useful `restriction`
  lints are denied by name.
- `std_instead_of_core` is denied, so items that live in `core` are imported
  from `core`. Clippy misses `use std::fmt;` and code behind
  `cfg(target_os = "macos")`. The rule `core-instead-of-std` finds those.
- Exceptions use `#[expect(lint, reason = …)]`, never `#[allow]`.
- `unsafe` needs `#[expect(unsafe_code, reason = …)]` and a `// SAFETY:` comment
  directly above the block.
- `clippy.toml` orders module items by kind only. Fields, variants and impl items
  keep their order.
- `rustfmt.toml` uses nightly options.

## Rules of this project

`drakeflake-lint` (`scripts/lint.sh`) holds the rules that clippy has no lint for.

- Rust structure: ast-grep rules in `crates/lint/rules/`. `architecture.yml`
  guards the decisions on who may do what, `code.yml` guards patterns.
- Comments, QML and JavaScript: Rust code in `crates/lint/src/rules/`.
- `ui-text` keeps the wording of the UI: buttons and actions in Title Case, check
  boxes and switches in sentence case, `…` instead of three dots, no `(s)`, no
  `…` at the end of a placeholder, and "Refresh" for reading again. The lists of
  names it lets pass are at the top of `rules/ui_text.rs`.
- In a YAML rule, `message` says what to do instead, `note` gives the reason, and
  `ignores` lists the files that may break it.
- Each YAML rule needs valid and invalid code in `crates/lint/src/structure/tests/`.
  A test fails without it, and when a file in `ignores` is gone.
- When a decision changes, change its rule in the same commit.

## Dev loop

- `scripts/dev.sh` rebuilds and restarts on changes to Rust, QML, the Nix
  templates or Cargo files. QML is read from `src/qml`, so QML edits restart
  without recompiling.
- Rust builds bake in the shell's Qt paths. Rebuild inside the shell after shell
  changes.
- Debug with Attach to Process. Debug builds allow it despite Yama.
