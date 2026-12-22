{
  inputs.nixpkgs.url = "https://releases.nixos.org/nixos/unstable/nixos-27.05pre1143916.23bf3288d87f/nixexprs.tar.zst";
  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      nodes = import ./nodes.nix;
      modules = name: [
        ./configuration.nix
        nodes.${name}.system
      ];
      host =
        name:
        nixpkgs.lib.nixosSystem {
          inherit system;
          modules = modules name;
        };
    in
    {
      # gamma has no entry here, so it cannot be bootstrapped.
      nixosConfigurations = {
        alpha = host "alpha";
        beta = host "beta";
      };
      colmenaHive = pkgs.colmena.makeHive (
        {
          meta.nixpkgs = pkgs;
        }
        // builtins.mapAttrs (name: node: {
          imports = modules name;
          inherit (node) deployment;
        }) nodes
      );
    };
}
