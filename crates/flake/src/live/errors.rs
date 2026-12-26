use std::fs;

use drakeflake_exec::LONG_TIMEOUT;
use drakeflake_explain::explain;

use super::*;

/// One mistake per key that the evaluation alone finds.
const MISTAKES: [(&str, &str); 13] = [
    ("undefined-variable", "{ networking.domain = domain; }"),
    ("syntax", "{ networking.domain = ; }"),
    (
        "missing-attribute",
        "{ config, ... }: { networking.domain = config.networking.domane; }",
    ),
    ("unknown-option", "{ networking.domane = \"x\"; }"),
    ("wrong-type", "{ networking.domain = 1; }"),
    ("conflict", "{ networking.hostName = \"other\"; }"),
    (
        "no-value",
        "{ config, lib, ... }: { options.demo = lib.mkOption { }; config.networking.domain = config.demo; }",
    ),
    (
        "recursion",
        "{ config, lib, ... }: { networking.hostName = lib.mkForce \"${config.networking.hostName}x\"; }",
    ),
    (
        "assertion",
        "{ assertions = [ { assertion = false; message = \"no\"; } ]; }",
    ),
    (
        "refused",
        "{ pkgs, ... }: { environment.systemPackages = [ pkgs.vscode ]; }",
    ),
    (
        "broken",
        "{ pkgs, ... }: { environment.systemPackages = [ (pkgs.hello.overrideAttrs { meta.broken = true; }) ]; }",
    ),
    (
        "network",
        "{ environment.etc.x.source = builtins.fetchurl { url = \"https://no-such-host.invalid/x\"; sha256 = \"sha256-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=\"; }; }",
    ),
    ("unknown", "{ networking.domain = throw \"no\"; }"),
];

#[test]
#[ignore = "needs DRAKEFLAKE_TEST_FLAKE and DRAKEFLAKE_TEST_HOST"]
fn live_errors_are_recognised() {
    let base = target();
    let folder = tempfile::tempdir().unwrap();

    for (key, module) in MISTAKES {
        let dir = folder.path().join(key);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("own.nix"), module).unwrap();

        let flake = format!(
            "{{ inputs.base.url = \"path:{}\"; outputs = {{ base, ... }}: {{ nixosConfigurations.broken = \
             base.nixosConfigurations.{}.extendModules {{ modules = [ ./own.nix ]; }}; }}; }}",
            base.flake, base.host
        );

        fs::write(dir.join("flake.nix"), flake).unwrap();

        let broken = Target {
            flake: dir.to_string_lossy().into_owned(),
            host: "broken".into(),
            kind: base.kind,
        };

        let system = broken
            .installable(&format!("{}.drvPath", broken.kind.build_attr()))
            .unwrap();

        let args = ["eval", "--raw", "--no-write-lock-file", &system];

        let error = broken.run_nix(&nix(), args, LONG_TIMEOUT).unwrap_err();

        let output = error.output().unwrap();
        assert_eq!(explain(output).unwrap().key(), key, "{output}");
    }
}
