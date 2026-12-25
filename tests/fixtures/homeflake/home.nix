{ lib, pkgs, ... }:
{
  imports = [
    ./sops.nix
    (lib.mkRenamedOptionModule [ "programs" "oldGit" ] [ "programs" "git" "package" ])
  ]
  ++ lib.optional (builtins.pathExists ./drakeflake.nix) ./drakeflake.nix;

  home.stateVersion = "26.11";
  home.packages = [ pkgs.hello ];
  programs.git.enable = true;
  programs.oldGit = pkgs.git;
  services.ssh-agent.enable = true;
}
