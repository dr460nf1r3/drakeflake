sys:
let
  overlay = pkgs: prev: { ${__ATTR__} = (__CUSTOMISED__) { inherit (sys) config; inherit pkgs prev; }; };
  changed = sys.extendModules { modules = [ { nixpkgs.overlays = [ overlay ]; } ]; };
  drv = p:
    let r = builtins.tryEval (builtins.unsafeDiscardStringContext (p.drvPath or ""));
    in if r.success then r.value else "";
  packages = system: system.config.environment.systemPackages or system.config.home.packages;
  now = builtins.listToAttrs (map (p: { name = drv p; value = null; }) (packages sys));
  after = map drv (packages changed);
  built = changed.config.system.build.toplevel or changed.config.home.activationPackage;
in
# The installed packages alone would hide a failure in the rest of the system.
builtins.seq built.drvPath {
  packages = builtins.length after;
  rebuilt = builtins.length (builtins.filter (d: !(now ? ${d})) after);
}
