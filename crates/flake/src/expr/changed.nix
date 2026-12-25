let
  flake = builtins.getFlake __FLAKE__;
  source = builtins.path { path = __COPY__; name = "source"; };
  outPath = source + __PREFIX__;
  sourceInfo = flake.sourceInfo // { outPath = source; };
  # As Nix itself calls a flake, with the inputs and the revision of the real one.
  outputs = (import (outPath + "/flake.nix")).outputs (flake.inputs // { inherit self; });
  self = outputs // sourceInfo // {
    inherit outPath outputs sourceInfo;
    inherit (flake) inputs;
    _type = "flake";
  };
  sys = self.__KIND__.__HOST__;
in {
  values = (__VALUES__) __WANTED__ sys;
  system = __SYSTEM__;
}
