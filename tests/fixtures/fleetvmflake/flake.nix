# The flake.lock comes from nix/vm-fleet-test.nix, which copies the nixpkgs entry of the
# repository's own lock. The url has to be the one in the repository's flake.nix.
{
  inputs.nixpkgs.url = "https://channels.nixos.org/nixos-unstable/nixexprs.tar.zst";
  outputs =
    { nixpkgs, ... }:
    {
      colmenaHive = import ./hive.nix {
        inherit nixpkgs;
        system = "x86_64-linux";
      };
    };
}
