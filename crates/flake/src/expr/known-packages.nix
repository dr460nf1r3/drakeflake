attrs: sys:
let
  inherit (sys.pkgs) lib;
  isPackage = attr:
    let r = builtins.tryEval (lib.isDerivation (lib.attrByPath (lib.splitString "." attr) null sys.pkgs));
    in r.success && r.value;
in builtins.filter isPackage attrs
