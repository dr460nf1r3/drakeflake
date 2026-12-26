wanted: sys:
let
  inherit (sys) pkgs;
  inherit (pkgs) lib;
  __NIXPKGS_PACKAGE__
  standing = attr: { arguments, version }:
    let
      found = builtins.tryEval (nixpkgsPackage pkgs attr);
      known = lib.functionArgs (found.value.override or { });
      read = builtins.tryEval (found.value.version or null);
      now = if read.success && builtins.isString read.value then builtins.unsafeDiscardStringContext read.value else null;
    in
    if !(found.success && builtins.isAttrs found.value) then null
    else {
      missing = builtins.filter (name: !(known ? ${name})) arguments;
      # Only when nixpkgs has at least the version that was chosen.
      reached = if version != null && now != null && builtins.compareVersions now version >= 0 then now else null;
    };
in builtins.mapAttrs standing wanted
