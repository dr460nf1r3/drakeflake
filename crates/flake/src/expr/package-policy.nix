attrs: sys:
let
  pkgs = sys.pkgs;
  lib = pkgs.lib;
  settings = pkgs.config or { };
  option = sys.options.nixpkgs.config or null;
  try = fallback: v:
    let r = builtins.tryEval (builtins.deepSeq v v); in if r.success then r.value else fallback;
  str = v: if builtins.isString v then builtins.unsafeDiscardStringContext v else null;
  resolved = v: if builtins.isFunction v then v { inherit lib pkgs; } else v;
  definitions = if option == null then [ ] else option.definitionsWithLocations or [ ];
  definedIn = name:
    try [ ] (map (d: str (toString d.file)) (builtins.filter (d: (resolved d.value) ? ${name}) definitions));
  sample = name: { file = name; value.allowUnfreePackages = [ name ]; };
  # Older versions drop one of two lists without a word, and nixpkgs may not know the setting.
  listMerges = try false (
    settings ? allowUnfreePackages
    && builtins.sort builtins.lessThan (option.type.merge option.loc [ (sample "a") (sample "b") ]).allowUnfreePackages
      == [ "a" "b" ]);
  flag = v: try false (v == true);
  denied = p: flag (!(p.meta.available or true));
  packageAt = attr:
    let found = builtins.tryEval (lib.attrByPath (lib.splitString "." attr) null pkgs);
    in if found.success && builtins.isAttrs found.value then found.value else null;
  pnameOf = p: try null (str (lib.getName p));
  refusedUnfree = p:
    let pname = pnameOf p; in
    denied p && flag (p.meta.unfree or false) && !(flag (settings.allowUnfree or false)
      || flag (builtins.elem pname (settings.allowUnfreePackages or [ ]))
      || flag ((settings.allowUnfreePredicate or (_: false)) p));
  policyOf = attr:
    let
      p = packageAt attr;
      inner = packageAt "${attr}-unwrapped";
      meta = p.meta or { };
      name = try null (str (p.name or null));
      pname = pnameOf p;
    in
    if p == null || name == null || pname == null then null
    else {
      inherit name pname;
      unfree = refusedUnfree p;
      # What a wrapper such as steam runs is refused on its own.
      also = if inner != null && refusedUnfree inner then builtins.filter (n: n != null && n != pname) [ (pnameOf inner) ] else [ ];
      insecure = denied p && flag (meta.insecure or false) && !(flag (
        if settings ? allowInsecurePredicate && settings.allowInsecurePredicate != null
        then settings.allowInsecurePredicate p
        else builtins.elem name (settings.permittedInsecurePackages or [ ])));
      broken = denied p && flag (meta.broken or false) && !(flag (settings.allowBroken or false));
      vulnerabilities = try [ ] (builtins.filter (v: v != null) (map str (meta.knownVulnerabilities or [ ])));
    };
in
{
  source = (__PKGS_SOURCE__) sys;
  pkgsFiles = try [ ] (map (f: str (toString f)) (sys.options.nixpkgs.pkgs.files or [ ]));
  inherit listMerges;
  overridden = try false ((option.highestPrio or 100) < 100);
  definedIn = lib.genAttrs [
    "allowUnfree"
    "allowUnfreePredicate"
    "permittedInsecurePackages"
    "allowInsecurePredicate"
  ] definedIn;
  packages = lib.genAttrs attrs policyOf;
}
