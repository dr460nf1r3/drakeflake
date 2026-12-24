{
  outputs = _: {
    nixosModules =
      let
        import = path: path;
      in
      {
        common-cpu-intel-cpu-only = import ./common/cpu/intel/cpu-only.nix;
        lenovo-thinkpad = import ./lenovo/thinkpad;
        lenovo-thinkpad-t480 = import ./lenovo/thinkpad/t480;
        lenovo-thinkpad-t480s = import ./lenovo/thinkpad/t480s;
      };
  };
}
