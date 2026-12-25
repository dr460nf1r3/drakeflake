  # An overlay of the app keeps the packages it changes in `drakeflakeUnchanged`.
  nixpkgsPackage = pkgs: attr:
    let
      inherit (pkgs) lib;
      path = lib.splitString "." attr;
    in lib.attrByPath path (lib.attrByPath path null pkgs) (pkgs.drakeflakeUnchanged or { });
