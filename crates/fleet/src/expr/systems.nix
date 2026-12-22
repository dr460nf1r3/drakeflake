system:
{ nodes, ... }:
builtins.mapAttrs (
  _name: node:
  let
    # A throw in one node stays inside that node. A failed build of an imported derivation does not.
    checked = builtins.tryEval (system node);
  in
  if checked.success then checked.value else null
) nodes
