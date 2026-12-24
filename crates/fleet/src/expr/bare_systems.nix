names:
{ nodes, lib, ... }:
let
  # A recorded commit is part of the system, so with it every commit changes every node.
  bare =
    node:
    (node.extendModules {
      modules = [ { system.configurationRevision = lib.mkForce null; } ];
    }).config.system.build.toplevel.outPath;
  checked = name: builtins.tryEval (bare nodes.${name});
  valueOf =
    name:
    let
      result = checked name;
    in
    if nodes ? ${name} && result.success then result.value else null;
in
lib.genAttrs names valueOf
