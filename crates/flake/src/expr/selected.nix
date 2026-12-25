_shard: skip: sys:
let
  __SIMPLIFY__
  __USER_FILES__
  __OPTION_AT__
  skipSet = builtins.listToAttrs (map (n: { name = n; value = true; }) skip);
  tree = __TREE__;
  owner = l: let r = builtins.tryEval ((ownerOf tree l).option or null); in if r.success then r.value else null;
  found = builtins.filter (o: o != null) (map (wanted: owner wanted.l) __NAMES__);
  named = map (o: { name = lib.showOption o.loc; option = o; }) found;
in builtins.listToAttrs (map (e: { name = e.name; value = entryOf e.option; })
  (builtins.filter (e: !(skipSet ? ${e.name})) named))
