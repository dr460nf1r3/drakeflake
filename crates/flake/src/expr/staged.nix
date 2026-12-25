let
  inherit (builtins)
    any
    elem
    head
    length
    pathExists
    readFile
    split
    ;

  flake = builtins.getFlake __FLAKE__;
  base = flake.__KIND__.__HOST__;
  replaced = map (name: "${flake.outPath}/${name}") __REPLACED__;

  # Nix drops a module only by its path. One that is loaded as a value would add its old settings to the new ones.
  entry = head replaced;
  isMarked = pathExists entry && length (split "_module[.]args" (readFile entry)) > 1;
  files = map toString base.options._module.args.files;
  isKept = isMarked && !any (path: elem path files) replaced;
in
if isKept then
  throw "The configuration does not import ${head __REPLACED__} by its path, so its saved settings cannot be left out. Write the path without `import`, or save the changes and check again."
else
  base.extendModules {
    modules = [
      { disabledModules = replaced; }
      __SETTINGS__
    ];
  }
