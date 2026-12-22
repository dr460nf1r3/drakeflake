record:
{ nodes, lib, ... }:
lib.mapAttrs (
  _name: node:
  let
    value = record lib node;
    # deepSeq forces every field, so a throw anywhere in one node stays inside that node.
    checked = builtins.tryEval (builtins.deepSeq value value);
  in
  if checked.success then checked.value else { broken = { }; }
) nodes
