# The options of sops-nix the app reads, so the self-test needs no further input.
{ lib, ... }:
{
  options.sops.secrets = lib.mkOption {
    default = { };
    type = lib.types.attrsOf (
      lib.types.submodule (
        { name, ... }:
        {
          options = {
            name = lib.mkOption {
              type = lib.types.str;
              default = name;
            };
            key = lib.mkOption {
              type = lib.types.str;
              default = name;
            };
            format = lib.mkOption {
              type = lib.types.str;
              default = "yaml";
            };
            path = lib.mkOption {
              type = lib.types.str;
              default = "/run/secrets/${name}";
            };
            sopsFile = lib.mkOption {
              type = lib.types.path;
              default = ./secrets/system.yaml;
            };
          };
        }
      )
    );
  };
}
