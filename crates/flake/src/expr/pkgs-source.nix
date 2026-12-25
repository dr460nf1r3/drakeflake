sys:
let
  nixpkgs = sys.options.nixpkgs or { };
  config = sys.pkgs.config or { };
  filled = name: !(builtins.elem (config.${name} or null) [ null false [ ] ]);
in
{
  # A home gets the settings of the `pkgs` it was made with as a default, and one more setting would replace them all.
  given = nixpkgs.pkgs.isDefined or (
    (nixpkgs.config.highestPrio or 100) > 100
    && builtins.any filled [ "allowUnfree" "allowUnfreePackages" "permittedInsecurePackages" ]
  );
  # The module for a finished `pkgs` leaves this option out.
  readOnly = !(nixpkgs ? system);
  special = sys._module.specialArgs ? pkgs;
}
