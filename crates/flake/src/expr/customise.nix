request: sys:
let
  inherit (sys) pkgs;
  inherit (pkgs) lib;
  source = (__PKGS_SOURCE__) sys;
  path = lib.splitString "." request.attr;
  top = builtins.length path == 1;
  guard = v: let r = builtins.tryEval (builtins.deepSeq v v); in if r.success then r.value else null;
  str = v: if builtins.isString v then builtins.unsafeDiscardStringContext v else null;
  __NIXPKGS_PACKAGE__
  found = builtins.tryEval (nixpkgsPackage pkgs request.attr);
  p = if found.success then found.value else null;
  formals = lib.functionArgs (p.override or { });
  names = builtins.attrNames formals;
  # What `callPackage` fills the arguments from.
  set = if top then { } else lib.attrByPath (lib.init path) { } pkgs;
  scope = pkgs // set;
  pick = wanted: builtins.intersectAttrs (lib.genAttrs wanted (_: null));
  # `override` shows the arguments of nixpkgs to its function only, so one bit comes back per question.
  asks = question:
    let r = builtins.tryEval (builtins.seq (p.override (given: if question given then { } else throw "no")) true);
    in r.success;
  unlike = wanted:
    if wanted == [ ] || asks (given: pick wanted given == pick wanted scope) then [ ]
    else if builtins.length wanted == 1 then wanted
    else
      let half = builtins.length wanted / 2;
      in unlike (lib.take half wanted) ++ unlike (lib.drop half wanted);
  own = if request.probe then lib.genAttrs (unlike names) (_: null) else { };
  isPackage = v: builtins.isAttrs v && (v.type or null) == "derivation";
  describe = v:
    if isPackage v then {
      kind = "package";
      name = guard (str (v.pname or v.name or null));
      version = guard (str (v.version or null));
    }
    else if builtins.isBool v || builtins.isInt v then { kind = builtins.typeOf v; value = v; }
    else if builtins.isString v then { kind = "string"; value = guard (str v); }
    else { kind = if lib.isFunction v then "function" else builtins.typeOf v; };
  isSet = v: builtins.isAttrs v && !(isPackage v) && !(lib.isFunction v);
  # An own value of nixpkgs can only be compared.
  ownPackage = name:
    let
      at = other: lib.attrByPath (lib.splitString "." other) null pkgs;
      same = other: asks (given:
        isPackage (at other) && given.${name}.name == (at other).name && given.${name}.outPath == (at other).outPath);
      base = builtins.head (builtins.split "[-_0-9]" name);
      nearby = builtins.filter (lib.hasPrefix base) (builtins.attrNames pkgs)
        ++ map (set: "${set}.${name}") [ "kdePackages" "python3Packages" "cudaPackages" ];
      match = lib.findFirst same null nearby;
    in { kind = "package"; } // lib.optionalAttrs (match != null) (describe (at match) // { attr = match; });
  describeOwn = name:
    let is = question: asks (given: question given.${name}); in
    if is (v: v == true) then describe true
    else if is (v: v == false) then describe false
    else if is (v: v == null) then describe null
    else if is isPackage then ownPackage name
    else if is builtins.isString then { kind = "string"; }
    else if is lib.isFunction then { kind = "function"; }
    else if is builtins.isAttrs then { kind = "set"; }
    else { kind = "unknown"; };
  # The package index holds no sets.
  alike = name:
    let base = builtins.head (builtins.split "[-_0-9]" name); in
    builtins.filter (other: guard (isSet pkgs.${other}) == true)
      (builtins.filter (other: builtins.match "${lib.escapeRegex base}[-_]?[0-9_]*" other != null) (builtins.attrNames pkgs));
  given = name:
    if own ? ${name} then describeOwn name // { own = true; }
    else if scope ? ${name} then
      let
        r = builtins.tryEval (describe scope.${name});
        value = if r.success then r.value else { kind = "broken"; };
      in value // lib.optionalAttrs (value.kind == "set") { sets = alike name; }
        // lib.optionalAttrs (set ? ${name}) { attr = lib.concatStringsSep "." (lib.init path ++ [ name ]); }
    else { };
  argument = name:
    let position = builtins.unsafeGetAttrPos name formals; in
    { given = given name; }
    // lib.optionalAttrs (position != null) { at = [ position.file position.line position.column ]; };
  arguments = lib.genAttrs names argument;
  files = lib.unique (builtins.concatMap (a: lib.optional (a ? at) (builtins.head a.at)) (builtins.attrValues arguments));
  tools = map (t: guard (str (t.pname or t.name or null))) (builtins.filter builtins.isAttrs (p.nativeBuildInputs or [ ]));
  unwrapped = request.attr + "-unwrapped";
  __PACKAGE_SOURCE__
in
if !isPackage p then null
else {
  inherit arguments source top;
  version = guard (str (p.version or null));
  sources = lib.genAttrs files (file: guard (builtins.unsafeDiscardStringContext (builtins.readFile file)));
  unwrapped = if top && pkgs ? ${unwrapped} then unwrapped else null;
  attributes = p ? overrideAttrs;
  upstream = packageSource;
  tools = guard tools;
  configures = guard (!(p.dontConfigure or false));
  tests = guard ((p.doCheck or false) || (p.doInstallCheck or false));
}
