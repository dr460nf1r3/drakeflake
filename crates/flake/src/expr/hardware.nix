sys:
let
  inherit (builtins)
    attrNames
    attrValues
    filter
    fromJSON
    map
    pathExists
    readFile
    ;

  cfg = sys.config;
  initrd = cfg.boot.initrd;
  readers = sys.pkgs.path + "/nixos/modules/hardware/facter/fingerprint/devices.json";
in
{
  mounts = map (fs: {
    point = fs.mountPoint;
    inherit (fs) device options;
  }) (filter (fs: fs.enable or true) (attrValues cfg.fileSystems));
  swaps = map (swap: {
    inherit (swap) device realDevice options;
  }) cfg.swapDevices;
  initrdModules =
    if initrd.enable or true then initrd.availableKernelModules ++ initrd.kernelModules else null;
  fingerprintReaders = if pathExists readers then attrNames (fromJSON (readFile readers)) else [ ];
}
