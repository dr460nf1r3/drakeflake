system:
let
  __PLAIN__
  listed = value: builtins.concatLists (builtins.filter builtins.isList (plain value));

  definitions = builtins.filter (definition: builtins.isAttrs definition.value) (
    system.options.nix.settings.definitionsWithLocations or [ ]
  );

  used =
    name:
    map (value: {
      inherit value;
      files = map (definition: toString definition.file) (
        builtins.filter (
          definition: builtins.elem value (listed (definition.value.${name} or [ ]))
        ) definitions
      );
    }) (system.config.nix.settings.${name} or [ ]);
in
if system.config.nix.enable or true then
  {
    enabled = true;
    substituters = used "substituters";
    keys = used "trusted-public-keys";
  }
else
  {
    enabled = false;
    substituters = [ ];
    keys = [ ];
  }
