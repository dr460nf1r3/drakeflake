# Rust with Cargo, the linter, the formatter and the language server.
{
  inputs.nixpkgs.url = "@nixpkgs@";

  outputs =
    { nixpkgs, ... }:
    {
      devShells =
        nixpkgs.lib.genAttrs
          [
            "x86_64-linux"
            "aarch64-linux"
            "aarch64-darwin"
          ]
          (
            system:
            let
              pkgs = nixpkgs.legacyPackages.${system};
            in
            {
              default = pkgs.mkShell {
                packages = [
                  pkgs.cargo
                  pkgs.clippy
                  pkgs.rust-analyzer
                  pkgs.rustc
                  pkgs.rustfmt
                ];
              };
            }
          );
    };
}
