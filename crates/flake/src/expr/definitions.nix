loc: sys:
let
  lib = sys.pkgs.lib;
  at = node: loc:
    if lib.isOption node then (if loc == [ ] then node else within (node.valueMeta or { }) loc)
    else if loc == [ ] || !(builtins.isAttrs node) || !(node ? ${builtins.head loc}) then null
    else at node.${builtins.head loc} (builtins.tail loc);
  within = meta: loc:
    if meta ? configuration then at meta.configuration.options loc
    else if meta ? attrs.${builtins.head loc} then within meta.attrs.${builtins.head loc} (builtins.tail loc)
    else null;
  opt = at sys.options loc;
  onlyDefault = opt.highestPrio >= (lib.mkOptionDefault null).priority;
  known = {
    default = opt ? default;
    files = if onlyDefault then [ ] else map toString opt.files;
  };
  found = builtins.tryEval (if opt == null then null else builtins.deepSeq known known);
in if found.success then found.value else null
