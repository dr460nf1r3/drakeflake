# Nothing runs at boot: a switch would stop an in-guest suite service mid-run.
{
  pkgs,
  src,
  drakeflake,
}:
let
  guest = pkgs.callPackage ./guest.nix { inherit src drakeflake; };
in
guest.debugVm {
  name = "drakeflake-debug-vm-lifecycle";
  display = 2;
}
