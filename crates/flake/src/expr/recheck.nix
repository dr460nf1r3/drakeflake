shard: skip: sys:
let
  __SIMPLIFY__
  __WALK__
  __USER_FILES__
  leaf = key: o:
    if hidden o then null
    else { _drakeflakeOption = lib.showOption o.loc; } // entryOf o;
  wanted = __NAME__;
  find = depth: path: node:
    builtins.concatMap (n:
      let key = if path == "" then n else path + "." + n; in
      if key == wanted then [ { name = key; value = visit depth key node.${n}; } ]
      else if !(lib.hasPrefix (key + ".") wanted) then [ ]
      else
        let v = node.${n}; in
        if builtins.isAttrs v && !(lib.isOption v) then find (depth + 1) key v else [ ])
      (builtins.attrNames node);
in builtins.listToAttrs (find 0 "" __TREE__)
