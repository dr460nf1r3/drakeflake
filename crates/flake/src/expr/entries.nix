loc: sys:
let
  __SIMPLIFY__
  __USER_FILES__
  __OPTION_AT__
  tree = __TREE__;
  attempt = fallback: v: let r = builtins.tryEval (builtins.deepSeq v v); in if r.success then r.value else fallback;
  ownerOf = node: rest:
    if lib.isOption node then { option = node; inherit rest; }
    else if rest == [ ] || !(builtins.isAttrs node) || !(node ? ${builtins.head rest}) then null
    else ownerOf node.${builtins.head rest} (builtins.tail rest);
  owner = ownerOf tree loc;
  __PLAIN__
  dig = rest: v:
    if rest == [ ] then plain v
    else builtins.concatMap (set:
      if builtins.isAttrs set && set ? ${builtins.head rest} then dig (builtins.tail rest) set.${builtins.head rest} else [ ])
      (plain v);
  pathsOf = depth: v:
    builtins.concatMap (set:
      if depth == 0 || !(builtins.isAttrs set) || set == { } || set ? _type || set ? outPath then [ [ ] ]
      else builtins.concatMap (n: map (rest: [ n ] ++ rest) (pathsOf (depth - 1) set.${n})) (builtins.attrNames set))
      (plain v);
  entriesOf = definition:
    builtins.concatMap (set: map (n: {
      name = n;
      file = toString definition.file;
      paths = attempt [ ] (pathsOf 4 set.${n});
    }) (builtins.filter (n: attempt true (plain set.${n} != [ ])) (builtins.attrNames set)))
      (builtins.filter builtins.isAttrs (dig owner.rest definition.value));
  all = builtins.tryEval (if owner == null then [ ] else owner.option.definitionsWithLocations or [ ]);
  config = pathIn loc cfgRoot;
  # An entry that works without it shows that an option is not needed.
  neededBy = at: name:
    (builtins.tryEval (builtins.seq (pathIn at config.${name}) true)).success;
  missing = path: node:
    builtins.concatMap (n:
      let o = node.${n}; at = path ++ [ n ]; in
      if lib.hasPrefix "_" n then [ ]
      else if lib.isOption o then
        (if (o.readOnly or false) || (o.internal or false) || attempt true o.isDefined then [ ] else [ at ])
      else if builtins.isAttrs o then missing at o
      else [ ])
      (builtins.attrNames node);
  names = attempt [ ] (if builtins.isAttrs config then builtins.attrNames config else [ ]);
  entry = optionAt tree (loc ++ [ "name" ]);
in {
  inherit names;
  definitions = builtins.concatMap (d: attempt [ ] (entriesOf d))
    (builtins.filter (d: isUserFile (toString d.file)) (if all.success then all.value else [ ]));
  required = if __REQUIRED__ then
    attempt [ ] (builtins.filter (at: builtins.all (neededBy at) names) (missing [ ] (entry.type.getSubOptions [ ])))
  else [ ];
}
