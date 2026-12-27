# The image of a host for one format, without the disks and the boot loader of the machine.
format: system:
let
  inherit (system.pkgs) lib;

  force = lib.mkOverride 10;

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
  disks = setByImage (lib.hasPrefix "${toString system.pkgs.path}/nixos/");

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
        systemd-boot.enable = force false;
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
      ++ lib.optional (system.options.boot ? lanzaboote) {
        boot.lanzaboote.enable = force false;
      }
      ++ [
        {
          boot = {
            initrd.luks.devices = force { };
            resumeDevice = force "";
            loader = bootLoader // {
              efi.canTouchEfiVariables = force false;
            };
          };
        }
      ];
  };

  image =
    (withDisks.extendModules {
      modules = disks withDisks [ "fileSystems" ] ++ disks withDisks [ "swapDevices" ] ++ [
        {
          fileSystems = lib.mkOverride 20 { };
          swapDevices = lib.mkOverride 20 [ ];
        }
      ];
    }).config;
in
{
  derivation = image.system.build.image.drvPath;
  file = image.image.filePath or null;
  # Such an image has no boot code for a BIOS.
  efi =
    let
      inherit (image.boot.loader) grub systemd-boot;
    in
    systemd-boot.enable || (grub.enable && grub.efiSupport && grub.devices == [ "nodev" ]);
}
