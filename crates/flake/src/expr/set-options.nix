_shard: skip: sys:
let
  __SIMPLIFY__
  __OPTION_AT__
  homes = sys.options.home-manager.users.valueMeta.attrs or { };
  trees = [ { user = null; prefix = [ ]; options = sys.options; } ]
    ++ builtins.concatMap (user: lib.optional (homes.${user} ? configuration.options) {
      inherit user;
      prefix = [ "home-manager" "users" user ];
      options = homes.${user}.configuration.options;
    }) (builtins.attrNames homes);
  optionOf = optionWith (_: _: null);
  # A system module can set an option of a user by its full name.
  inTree = tree: loc:
    if tree.user != null && lib.take 3 loc == tree.prefix then lib.drop 3 loc else loc;
  row = o:
    let
      all = o.definitionsWithLocations;
      merged = definitions: safe (o.type.merge o.loc definitions);
      without = index:
        let others = lib.take index all ++ lib.drop (index + 1) all; in
        if others != [ ] then { without = merged others; }
        else lib.optionalAttrs (o ? default) { without = merged [ { file = ""; value = o.default; } ]; };
    in {
      value = merged all;
      definitions = lib.imap0 (index: definition: { file = toString definition.file; } // without index) all;
    };
  found = tree: map (asked:
    let loc = inTree tree asked; option = optionOf tree.options loc; name = lib.showOption (tree.prefix ++ loc); in
    lib.optional (option != null && !(builtins.elem name skip)) {
      inherit name;
      value = { inherit (tree) user; inherit loc; } // row option;
    }) __WANTED__;
in builtins.listToAttrs (builtins.concatLists (builtins.concatMap found trees))
