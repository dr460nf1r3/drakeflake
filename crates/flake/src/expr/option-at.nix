  optionAt = node: loc:
    if lib.isOption node then (if loc == [ ] then node else optionIn node.type loc)
    else if loc == [ ] || !(builtins.isAttrs node) || !(node ? ${builtins.head loc}) then null
    else optionAt node.${builtins.head loc} (builtins.tail loc);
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
