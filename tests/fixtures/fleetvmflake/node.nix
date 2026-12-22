# What a node VM boots with and what the hive deploys to it have in common.
{ lib, ... }:
{
  # NixOS tests leave the switch script out, and a deploy and a roll back both run it.
  system.switch.enable = true;
  # The VM boots its kernel directly, so there is no disk a boot loader could go to.
  boot.loader.grub.enable = false;

  documentation.enable = lib.mkForce false;
  nix.settings.substituters = lib.mkForce [ ];
  services.openssh.enable = true;
  system.stateVersion = "26.11";
}
