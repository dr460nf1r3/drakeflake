  nixpkgsRoot = toString sys.pkgs.path;
  frameworkRoots = __FRAMEWORK_ROOTS__;
  isUserFile = f:
    builtins.isString f && lib.hasPrefix "/" f
    && (!(lib.hasPrefix nixpkgsRoot f) || f == nixpkgsRoot + "/flake.nix")
    && !(builtins.any (root: lib.hasPrefix root f) frameworkRoots);
  filesOf = o:
    let r = builtins.tryEval (builtins.filter isUserFile (map toString (o.files or [ ]))); in
    if r.success then builtins.deepSeq r.value r.value else [ ];
  byModule = o:
    let r = builtins.tryEval ((o.highestPrio or 9999) < (lib.mkOptionDefault null).priority); in
    r.success && r.value;
  # Only values the user defines are evaluated, since all of them take minutes and broken defaults force retries.
  entryOf = o:
    let u = filesOf o; in
    { u = u; }
    // lib.optionalAttrs (u != [ ]) { v = valueAt o.loc; }
    // lib.optionalAttrs (u == [ ] && byModule o) { m = true; };
