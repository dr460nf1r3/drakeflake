wanted: sys:
let
  inherit (sys) pkgs;
  inherit (pkgs) lib;
  __NIXPKGS_PACKAGE__
  missing = attr: names:
    let
      found = builtins.tryEval (nixpkgsPackage pkgs attr);
      known = lib.functionArgs (found.value.override or { });
    in
    if !(found.success && builtins.isAttrs found.value) then null
    else builtins.filter (name: !(known ? ${name})) names;
in builtins.mapAttrs missing wanted
