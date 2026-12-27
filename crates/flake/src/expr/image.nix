# The image of a host for one format, without the disks and the boot loader of the machine.
format: system:
let
  inherit (system.pkgs) lib;

  force = lib.mkOverride 10;

  isInNixpkgs = lib.hasPrefix "${toString system.pkgs.path}/nixos/";

  # A format of the user can set these on purpose, one of nixpkgs only gets them from the host.
  isOwn =
    !(builtins.any (
      { file, value, ... }: value ? ${format} && isInNixpkgs (toString file)
    ) system.options.image.modules.definitionsWithLocations);
  unlessOwn = lib.mkOverride (if isOwn then 30 else 10);

  # What an image sets for an option that the host may set too.
  setByImage =
    keep: whole: path:
    let
      definitions = from: (lib.getAttrFromPath path from.options).definitionsWithLocations;
      ofHost = map (definition: definition.file) (definitions system);
    in
    map (definition: lib.setAttrByPath path (lib.mkOverride 20 definition.value)) (
      builtins.filter ({ file, ... }: !(builtins.elem file ofHost) || keep file) (definitions whole)
    );

  setting = setByImage (_: false);
  # The host may use the module of nixpkgs that also describes the disks of the image. A module inside
  # the flake.nix of the host counts as one of the flake.nix of nixpkgs.
  disks = setByImage isInNixpkgs;

  withHost = system.extendModules { modules = [ system.config.image.modules.${format} ]; };

  bootLoader =
    if withHost.config.image ? efiSupport then
      let
        efi = withHost.config.image.efiSupport;
      in
      {
        systemd-boot.enable = force efi;
        grub = {
          enable = force (!efi);
          efiSupport = force false;
          device = force "";
          devices = force [ "/dev/vda" ];
        };
      }
    else
      {
        systemd-boot.enable = unlessOwn false;
        grub.enable = lib.mkIf withHost.config.boot.isContainer (force false);
      };

  # The disks are read from here, since nixpkgs looks at the boot loader for some of them.
  withDisks = withHost.extendModules {
    modules =
      builtins.concatMap (setting withHost) [
        [ "boot" "loader" "timeout" ]
        [ "boot" "loader" "grub" "enable" ]
        [ "boot" "loader" "grub" "device" ]
      ]
      ++ lib.optionals isOwn (
        builtins.concatMap (setting withHost) [
          [ "boot" "loader" "systemd-boot" "enable" ]
          [ "boot" "initrd" "luks" "devices" ]
          [ "boot" "resumeDevice" ]
        ]
      )
      ++ lib.optional (system.options.boot ? lanzaboote) {
        boot.lanzaboote.enable = force false;
      }
      ++ [
        {
          boot = {
            initrd.luks.devices = lib.mkOverride (if isOwn then 20 else 10) { };
            resumeDevice = unlessOwn "";
            loader = bootLoader // {
              efi.canTouchEfiVariables = force false;
            };
          };
        }
      ];
  };

  image =
    (withDisks.extendModules {
      modules =
        disks withDisks [ "fileSystems" ]
        ++ disks withDisks [ "swapDevices" ]
        ++ [
          {
            fileSystems = lib.mkOverride 20 { };
            swapDevices = lib.mkOverride 20 [ ];
          }
        ];
    }).config;
in
{
  derivation = image.system.build.image.drvPath;
  # An option without a value throws, and the build does not need the name.
  file =
    let
      path = builtins.tryEval (image.image.filePath or null);
    in
    if path.success then path.value else null;
  efi =
    let
      inherit (image.boot.loader) grub systemd-boot;
    in
    systemd-boot.enable || (grub.enable && grub.efiSupport && grub.devices == [ "nodev" ]);
}
