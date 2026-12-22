{ nixpkgs, system }:
let
  pkgs = nixpkgs.legacyPackages.${system};

  # The test driver numbers its machines by name, so alpha is .1 and beta is .2.
  # No machine has .9, so gamma is always down.
  hostNumbers = {
    alpha = 1;
    beta = 2;
    gamma = 9;
    delta = 10;
  };
  address = name: "192.168.1.${toString hostNumbers.${name}}";

  # A switch keeps the driver's shell, the mounts and the network only when the new system
  # defines them exactly as the test driver does.
  guest =
    name:
    { modulesPath, ... }:
    {
      imports = [
        ./node.nix
        (modulesPath + "/virtualisation/qemu-vm.nix")
        (modulesPath + "/testing/test-instrumentation.nix")
      ];
      networking.hostName = name;
      networking.interfaces.eth1 = {
        ipv4.addresses = [
          {
            address = address name;
            prefixLength = 24;
          }
        ];
        ipv6.addresses = [
          {
            address = "2001:db8:1::${toString hostNumbers.${name}}";
            prefixLength = 64;
          }
        ];
      };
    };

  deployed =
    { pkgs, ... }:
    {
      environment.etc."fleet-vm-deployed".text = "deployed by colmena\n";
      # The review looks for this package among the changes.
      environment.systemPackages = [ pkgs.hello ];
      systemd.services.fleet-probe = {
        wantedBy = [ "multi-user.target" ];
        serviceConfig = {
          Type = "oneshot";
          RemainAfterExit = true;
        };
        script = "echo the fleet probe ran";
      };
    };

  node = name: deployment: {
    imports = [
      (guest name)
      deployed
    ];
    deployment = {
      targetHost = address name;
    }
    // deployment;
  };
in
pkgs.colmena.makeHive {
  meta.nixpkgs = pkgs;

  alpha = node "alpha" {
    tags = [ "web" ];
    # Not a secret. It makes colmena run its key upload.
    keys."web.env".text = "PORT=80";
  };
  beta = node "beta" {
    tags = [ "db" ];
    buildOnTarget = true;
  };
  gamma = node "gamma" { };
  # Its system and its address both throw, as an unset value in a real hive does.
  delta = {
    imports = [ (guest "delta") ];
    environment.etc."fleet-vm-broken".text = throw "delta has no system yet";
    deployment.targetHost = throw "delta has no address yet";
  };
}
