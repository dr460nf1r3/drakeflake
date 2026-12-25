{ config, pkgs, prev ? pkgs }:
let
  inherit (pkgs) lib;
  __NIXPKGS_PACKAGE__
  drakeflakeBase = nixpkgsPackage prev __ATTR__;
in
__PACKAGE__
