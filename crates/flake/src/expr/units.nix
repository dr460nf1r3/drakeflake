sys:
let
  __SIMPLIFY__
  __USER_FILES__
  __PLAIN__
  tree = __TREE__;
  attempt = fallback: v: let r = builtins.tryEval (builtins.deepSeq v v); in if r.success then r.value else fallback;
  kinds = {
    services = "service";
    timers = "timer";
    sockets = "socket";
    paths = "path";
    targets = "target";
    slices = "slice";
  };
  # The names are read one definition at a time, so a broken one hides no other.
  namesOf = value:
    builtins.concatMap (set: builtins.filter (n: attempt true (plain set.${n} != [ ])) (builtins.attrNames set))
      (builtins.filter builtins.isAttrs (plain value));
  read = kind: user: option:
    builtins.concatMap (d: attempt [ ] (map (name: {
      inherit kind name user;
      file = toString d.file;
      own = isUserFile (toString d.file);
    }) (namesOf d.value)))
      (let all = builtins.tryEval (option.definitionsWithLocations or [ ]); in if all.success then all.value else [ ]);
  below = user: node: builtins.concatMap (n: read kinds.${n} user (node.${n} or { })) (builtins.attrNames kinds);
in
  below false (tree.systemd or { })
  ++ below true (tree.systemd.user or { })
  ++ read "mount" false (tree.fileSystems or { })
  ++ read "modular" false (tree.system.services or { })
