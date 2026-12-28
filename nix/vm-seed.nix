{
  pkgs,
  src,
}:
let
  system = pkgs.stdenv.hostPlatform.system;

  pinned =
    (builtins.fromJSON (builtins.readFile (src + "/tests/fixtures/testflake/flake.lock")))
    .nodes.nixpkgs.locked;

  nixpkgsSrc = builtins.fetchTree pinned;

  nixpkgs = (import (nixpkgsSrc + "/flake.nix")).outputs { self = nixpkgs // nixpkgsSrc; };

  fixturePkgs = import nixpkgsSrc { inherit system; };

  evalFixture =
    name:
    nixpkgs.lib.nixosSystem {
      inherit system;
      modules = [ (src + "/tests/fixtures/${name}/configuration.nix") ];
    };

  testhostEvaled = evalFixture "testflake";

  # Without its closure in the image the offline guest build bootstraps the toolchain instead.
  # `mkBefore` matches the merge order of the generated files' nested import.
  selftesthostEvaled = testhostEvaled.extendModules {
    modules = [
      (
        { lib, pkgs, ... }:
        {
          networking.hostName = lib.mkOverride 90 "selftest-host";
          environment.systemPackages = lib.mkBefore [ pkgs.hello ];
        }
      )
    ];
  };

  manualOptions =
    (testhostEvaled.extendModules {
      modules = [
        (
          { lib, options, ... }:
          {
            documentation = {
              enable = lib.mkForce true;
            }
            // lib.optionalAttrs (options.documentation ? nixos) {
              nixos.enable = lib.mkForce true;
              nixos.includeAllModules = lib.mkForce true;
            };
          }
        )
      ];
    }).config.system.build.manual.optionsJSON;
in
{
  inherit nixpkgsSrc manualOptions;
  testhost = testhostEvaled.config.system.build.toplevel;
  selftesthost = selftesthostEvaled.config.system.build.toplevel;
  lifecyclehost = (evalFixture "lifecycleflake").config.system.build.toplevel;
  inherit (fixturePkgs)
    hello
    xterm
    cowsay
    ;
}
