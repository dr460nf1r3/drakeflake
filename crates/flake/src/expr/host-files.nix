hosts:
let
  files = module: if module.disabled or false then [ ] else [ (toString module.file) ] ++ builtins.concatMap files module.imports;
  of = system:
    let
      all = if system ? graph then builtins.concatMap files system.graph else null;
      tried = builtins.tryEval (builtins.deepSeq all all);
    in
    if !tried.success || tried.value == null then null
    else builtins.attrNames (builtins.listToAttrs (map (file: { name = builtins.unsafeDiscardStringContext file; value = null; }) tried.value));
in builtins.mapAttrs (_: of) hosts
