system:
let
  inherit (system.pkgs) lib;

  ofNixpkgs = lib.hasPrefix "${toString system.pkgs.path}/nixos/";
  ofUser = definition: !(ofNixpkgs (toString definition.file));
in
{
  all = builtins.attrNames system.config.system.build.images;
  own = builtins.concatMap (definition: builtins.attrNames definition.value) (
    builtins.filter ofUser system.options.image.modules.definitionsWithLocations
  );
}
