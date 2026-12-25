# The options of sops-nix the app reads and sets, so the self-test needs no further input.
{ config, lib, ... }:
let
  inherit (lib) mkOption types;
  cfg = config.sops;
in
{
  options.sops = {
    defaultSopsFile = mkOption { type = types.path; };
    defaultSopsFormat = mkOption {
      type = types.str;
      default = "yaml";
    };
    defaultSopsKey = mkOption {
      type = types.nullOr types.str;
      default = null;
    };
    secrets = mkOption {
      default = { };
      type = types.attrsOf (
        types.submodule (
          { name, config, ... }:
          {
            options = {
              name = mkOption {
                type = types.str;
                default = name;
              };
              key = mkOption {
                type = types.str;
                default = if cfg.defaultSopsKey != null then cfg.defaultSopsKey else name;
              };
              format = mkOption {
                type = types.str;
                default = cfg.defaultSopsFormat;
              };
              path = mkOption {
                type = types.str;
                default = "/run/secrets${lib.optionalString config.neededForUsers "-for-users"}/${name}";
              };
              mode = mkOption {
                type = types.str;
                default = "0400";
              };
              owner = mkOption {
                type = types.nullOr types.str;
                default = null;
              };
              group = mkOption {
                type = types.nullOr types.str;
                default = null;
              };
              restartUnits = mkOption {
                type = types.listOf types.str;
                default = [ ];
              };
              neededForUsers = mkOption {
                type = types.bool;
                default = false;
              };
              sopsFile = mkOption {
                type = types.path;
                default = cfg.defaultSopsFile;
              };
            };
          }
        )
      );
    };
  };
  config.sops.defaultSopsFile = lib.mkDefault ./secrets/system.yaml;
}
