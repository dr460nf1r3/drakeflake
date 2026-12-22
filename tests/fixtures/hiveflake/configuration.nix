{ lib, ... }:
{
  imports = lib.optional (builtins.pathExists ./drakeflake.nix) ./drakeflake.nix;

  # A stand-in for disko's option, so the fixture needs no disko input.
  options.disko.devices.disk = lib.mkOption {
    type = lib.types.attrsOf (
      lib.types.submodule {
        options.device = lib.mkOption { type = lib.types.str; };
      }
    );
    default = { };
  };

  config = {
    boot.loader.grub.device = "nodev";
    fileSystems."/" = {
      device = "/dev/disk/by-label/nixos";
      fsType = "ext4";
    };
    nixpkgs.flake.setFlakeRegistry = lib.mkForce false;
    nixpkgs.flake.setNixPath = lib.mkForce false;
    services.openssh.enable = true;
    system.stateVersion = "26.05";
  };
}
