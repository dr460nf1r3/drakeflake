args: sys:
let
  pkgs = sys.pkgs;
  lib = pkgs.lib;
  source = import (builtins.fetchTarball { inherit (args) url sha256; }) {
    inherit (pkgs.stdenv.hostPlatform) system;
    inherit (pkgs) config;
    overlays = [ ];
  };
  version =
    attr:
    let
      p = lib.attrByPath (lib.splitString "." attr) null source;
      found = builtins.tryEval (if lib.isDerivation p then toString (p.version or "") else null);
    in
    if found.success then found.value else null;
in
lib.genAttrs args.attrs version
