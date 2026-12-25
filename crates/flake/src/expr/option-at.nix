  # The first option on the way to `loc`, with the rest of the path.
  ownerOf = node: loc:
    if lib.isOption node then { option = node; rest = loc; }
    else if loc == [ ] || !(builtins.isAttrs node) || !(node ? ${builtins.head loc}) then null
    else ownerOf node.${builtins.head loc} (builtins.tail loc);
  # `below` gets that option and a rest that is not empty.
  optionWith = below: node: loc:
    let owner = ownerOf node loc; in
    if owner == null then null
    else if owner.rest == [ ] then owner.option
    else below owner.option owner.rest;
  optionAt = optionWith (option: optionIn option.type);
  # Below an option, a set of entries takes one part of the path as the name of the entry.
  optionIn = t: loc:
    let
      name = t.name or "";
      inner = t.nestedTypes.elemType or t.nestedTypes.finalType or null;
    in
    if loc == [ ] then { _type = "option"; type = t; }
    else if name == "submodule" then optionAt (t.getSubOptions [ ]) loc
    else if inner == null then null
    else optionIn inner (if builtins.elem name [ "attrsOf" "lazyAttrsOf" "dagOf" ] then builtins.tail loc else loc);
