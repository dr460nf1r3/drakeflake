system: name:
{ nodes, ... }:
system (builtins.getAttr name nodes)
