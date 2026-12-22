lib: node:
let
  c = node.config;
  d = c.deployment;
in
{
  inherit (d)
    targetHost
    targetPort
    targetUser
    tags
    buildOnTarget
    allowLocalDeployment
    replaceUnknownProfiles
    ;
  keys = builtins.attrNames d.keys;
  system = node.pkgs.stdenv.hostPlatform.system;
  hostName = c.networking.hostName;
  # A disk whose device is set elsewhere, or not at all, must not fail the whole node.
  disks = lib.mapAttrsToList (
    name: disk:
    let
      device = builtins.tryEval disk.device;
    in
    if device.success then device.value else name
  ) (c.disko.devices.disk or { });
}
