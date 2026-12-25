# The options of the Home Manager module of sops-nix the app reads and sets, so the self-test needs no further input.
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
    defaultSymlinkPath = mkOption {
      type = types.str;
      default = "${config.xdg.configHome}/sops-nix/secrets";
    };
    secrets = mkOption {
      default = { };
      type = types.attrsOf (
        types.submodule (
          { name, ... }:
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
                default = "${cfg.defaultSymlinkPath}/${name}";
              };
              mode = mkOption {
                type = types.str;
                default = "0400";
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
  config.sops.defaultSopsFile = lib.mkDefault ./secrets/alice.yaml;
}
