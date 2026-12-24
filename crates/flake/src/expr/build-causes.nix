wanted: sys:
let
  pkgs = sys.pkgs;
  lib = pkgs.lib;
  native = pkgs.stdenv.hostPlatform.config == pkgs.stdenv.buildPlatform.config;
  stock = import pkgs.path {
    localSystem = pkgs.stdenv.buildPlatform;
    config = pkgs.config;
    overlays = [ ];
  };
  guard = v: let r = builtins.tryEval v; in if r.success then r.value else null;
  derivation = set: name: guard (builtins.unsafeDiscardStringContext (set.${name}.drvPath or ""));
  isUnfree = name: guard (builtins.any (l: builtins.isAttrs l && !(l.free or true)) (lib.toList (pkgs.${name}.meta.license or [ ])));
  # An attribute of the same name may be another build, so nothing is said about it.
  cause = drv: name:
    if derivation pkgs name != drv then null
    else if native && pkgs.overlays != [ ] && derivation stock name != drv then "overlay"
    else if isUnfree name == true then "unfree"
    else null;
in
lib.filterAttrs (_: found: found != null) (builtins.mapAttrs cause wanted)
