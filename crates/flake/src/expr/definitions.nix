loc: sys:
let
  lib = sys.pkgs.lib;
  __OPTION_AT__
  at = optionWith (option: within (option.valueMeta or { }));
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
