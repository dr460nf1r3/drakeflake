record: name:
{ nodes, lib, ... }:
let
  value = record lib (builtins.getAttr name nodes);
in
builtins.deepSeq value null
