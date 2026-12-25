{ user, attr, lists }: sys:
let
  __SIMPLIFY__
  tree = __TREE__;
  attempt = fallback: v: let r = builtins.tryEval (builtins.deepSeq v v); in if r.success then r.value else fallback;
  # Home Manager can have a package set of its own.
  pkgs =
    if user == null then sys.pkgs
    else sys.options.home-manager.users.valueMeta.attrs.${user}.configuration._module.args.pkgs or sys.pkgs;
  found = builtins.tryEval (lib.attrByPath (lib.splitString "." attr) null pkgs);
  known = found.success && attempt false (lib.isDerivation found.value);
  wanted = attempt null (if known then { name = plainText found.value.name; path = plainText found.value.outPath; } else null);
  plainText = builtins.unsafeDiscardStringContext;
  # The name comes first, since a path needs the whole derivation.
  same = p: attempt false (builtins.isAttrs p && plainText (p.name or "") == wanted.name && plainText (p.outPath or "") == wanted.path);
  holds = v: wanted != null && builtins.isList v && builtins.any same v;
  __PLAIN__
  dig = rest: v:
    if rest == [ ] then plain v
    else builtins.concatMap (set:
      if builtins.isAttrs set && set ? ${builtins.head rest} then dig (builtins.tail rest) set.${builtins.head rest} else [ ])
      (plain v);
  ownerOf = node: rest:
    if lib.isOption node then { option = node; inherit rest; }
    else if rest == [ ] || !(builtins.isAttrs node) || !(node ? ${builtins.head rest}) then null
    else ownerOf node.${builtins.head rest} (builtins.tail rest);
  listAt = loc:
    let
      owner = ownerOf tree loc;
      all = builtins.tryEval (if owner == null then [ ] else owner.option.definitionsWithLocations or [ ]);
      value = builtins.tryEval (pathIn loc cfgRoot);
    in {
      holds = if value.success then holds value.value else null;
      definitions = builtins.concatMap (d: attempt [ ] (map (v: {
        file = toString d.file;
        holds = holds v;
      }) (dig owner.rest d.value))) (if all.success then all.value else [ ]);
    };
in {
  inherit known;
  accepted = wanted != null;
  lists = map listAt lists;
}
