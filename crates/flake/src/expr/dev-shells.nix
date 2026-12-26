# Called with the shells of one platform, or with the one that is read alone.
let
  describe =
    package:
    let
      parsed = builtins.parseDrvName (package.name or "");
    in
    {
      name = package.pname or parsed.name;
      version = package.version or parsed.version;
    };
in
builtins.mapAttrs (
  _: shell: {
    # mkShell keeps `packages` in here.
    packages = map describe (
      builtins.filter builtins.isAttrs ((shell.nativeBuildInputs or [ ]) ++ (shell.buildInputs or [ ]))
    );
    hook = (shell.shellHook or "") != "";
  }
)
