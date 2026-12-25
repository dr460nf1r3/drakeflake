  nameOf = p:
    let r = builtins.tryEval (
      let n = p.pname or (builtins.parseDrvName (p.name or "")).name; in
      if builtins.isString n then builtins.unsafeDiscardStringContext n else null);
    in if r.success then r.value else null;
