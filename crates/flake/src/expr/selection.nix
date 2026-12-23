let
  tree = __OPTIONS__;
  wanted = __WANTED__;
  used = map (loc: lib.optionalAttrs (lib.hasAttrByPath loc tree) (lib.setAttrByPath loc (lib.getAttrFromPath loc tree))) wanted.roots;
  added = map ({ at, known }: lib.setAttrByPath at (removeAttrs (lib.attrByPath at { } tree) known)) wanted.groups;
in builtins.foldl' lib.recursiveUpdate { } (used ++ added)
