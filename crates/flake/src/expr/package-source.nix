  # What the source of `p` tells about another version of it.
  packageSource =
    let
      try = v: let r = builtins.tryEval v; in if r.success then r.value else null;
      src = try (p.src or null);
      field = name: guard (str (src.${name} or null));
      owner = field "owner";
      repo = field "repo";
      at = lib.removePrefix "refs/tags/" (toString (if field "tag" != null then field "tag" else field "rev"));
      known = owner != null && repo != null && at != "";
      # Anything that a plain call does not repeat, such as submodules, would be lost.
      again = pkgs.fetchFromGitHub { inherit owner repo; inherit (src) rev; hash = src.outputHash; };
      attributes = p.drvAttrs or { };
      isFixed = name:
        let v = try attributes.${name}; in
        isPackage v && try (v.outputHash or null) != null;
      fixed = builtins.filter isFixed (lib.subtractLists [ "src" "srcs" "patches" ] (builtins.attrNames attributes));
    in {
      name = guard (str (p.name or null));
      inherit owner repo;
      at = if known then at else null;
      plain = known && guard (again.url == src.url && again.postFetch == src.postFetch) == true;
      # Dependencies that were downloaded for exactly this version.
      hashed = lib.unique (builtins.filter (name: guard ((p.${name} or null) != null) == true) [
        "vendorHash" "cargoDeps" "npmDeps" "pnpmDeps" "yarnOfflineCache" "offlineCache" "mixFodDeps" "composerVendor"
        "fetchedMavenDeps" "mitmCache" "nugetDeps" "pubspecLock" "zigDeps" "copyShardDeps"
      ] ++ fixed);
      patches = guard (map (patch: str (patch.name or (baseNameOf (toString patch)))) (p.patches or [ ]));
    };
