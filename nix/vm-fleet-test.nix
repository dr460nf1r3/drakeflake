# The fleet code against a real colmena. The other tests use a stub that prints recorded output.
{
  pkgs,
  src,
  nixpkgsSource,
  integrationTests,
}:
let
  inherit (pkgs) lib;
  system = pkgs.stdenv.hostPlatform.system;
  fixture = src + "/tests/fixtures/fleetvmflake";

  urlOf = flake: (import flake).inputs.nixpkgs.url;
  repoLock = builtins.fromJSON (builtins.readFile (src + "/flake.lock"));

  # A lock of its own would go stale with every update of the repository's lock, and the guest
  # would then ask for a nixpkgs that is not in its store.
  lock = pkgs.writeText "fleet-vm-flake.lock" (
    builtins.toJSON {
      inherit (repoLock) version;
      root = "root";
      nodes = {
        inherit (repoLock.nodes) nixpkgs;
        root.inputs.nixpkgs = "nixpkgs";
      };
    }
  );

  hiveFlake =
    assert lib.assertMsg (
      urlOf (fixture + "/flake.nix") == urlOf (src + "/flake.nix")
    ) "tests/fixtures/fleetvmflake/flake.nix needs the nixpkgs url of the repository's flake.nix";
    pkgs.runCommand "vm-fixture-fleetvmflake" { } ''
      cp -r ${fixture} $out
      chmod -R u+w $out
      substituteInPlace $out/flake.nix --replace-fail x86_64-linux ${system}
      cp ${lock} $out/flake.lock
    '';

  # The guest evaluates the same hive to the same paths and finds them in its store, so
  # nothing is built offline.
  hive = import (fixture + "/hive.nix") {
    nixpkgs = nixpkgsSource;
    inherit system;
  };

  addressOf = name: hive.nodes.${name}.config.deployment.targetHost;

  machine = {
    virtualisation = {
      graphics = false;
      # QEMU's `-cpu max` exposes features the host kernel does not run and the guest oopsed. `-cpu host` wins as the last option.
      qemu.options = [ "-cpu host" ];
    };
    # Kernel messages on hvc0 corrupt the driver's base64 replies, so the serial port keeps them.
    boot.kernelParams = [ "console=ttyS0,115200n8" ];
  };

  target = {
    imports = [
      machine
      (fixture + "/node.nix")
    ];
    virtualisation.memorySize = 2048;
  };
in
pkgs.testers.runNixOSTest {
  name = "drakeflake-vm-fleet";

  nodes = {
    alpha = target;
    beta = {
      imports = [ target ];
      # beta builds on itself, and a build there has no network either.
      virtualisation.additionalPaths = [ hive.toplevel.beta ];
    };
    deployer = {
      imports = [ machine ];
      virtualisation = {
        cores = 4;
        memorySize = 8192;
        additionalPaths = [
          "${nixpkgsSource}"
          # makeHive imports its code from here.
          pkgs.colmena.src
          hive.toplevel.alpha
          hive.toplevel.beta
          hive.toplevel.gamma
        ];
      };
      nix.settings = {
        substituters = lib.mkForce [ ];
        experimental-features = [
          "nix-command"
          "flakes"
        ];
      };
      # The driver's shell reads the profile. Long commands break its serial transport.
      environment.variables = {
        DRAKEFLAKE_VM_GUEST = "1";
        DRAKEFLAKE_COLMENA = lib.getExe pkgs.colmena;
        DRAKEFLAKE_TEST_HIVE = "/tmp/fleet-hive";
        DRAKEFLAKE_TEST_HIVE_STATE = "/tmp/fleet-state";
      };
    };
  };

  testScript =
    { nodes, ... }:
    assert lib.assertMsg (
      nodes.alpha.networking.primaryIPAddress == addressOf "alpha"
      && nodes.beta.networking.primaryIPAddress == addressOf "beta"
      && nodes.deployer.networking.primaryIPAddress != addressOf "gamma"
    ) "the addresses in tests/fixtures/fleetvmflake/hive.nix are not those of the VMs";
    ''
      import datetime as dt

      start_all()
      deployer.wait_for_unit("multi-user.target")

      deployer.succeed("mkdir -p -m 700 /root/.ssh /tmp/fleet-state")
      deployer.succeed("ssh-keygen -q -t ed25519 -N \"\" -f /root/.ssh/id_ed25519")
      pubkey = deployer.succeed("cat /root/.ssh/id_ed25519.pub").strip()
      deployer.succeed("cp -r --no-preserve=mode ${hiveFlake} /tmp/fleet-hive")

      for node in [alpha, beta]:
          node.wait_for_unit("multi-user.target")
          node.wait_for_unit("sshd.service")
          node.succeed("mkdir -p -m 700 /root/.ssh")
          node.succeed(f"echo '{pubkey}' > /root/.ssh/authorized_keys")
          # A VM boots without a system profile. An installed node always has one, and the
          # roll back record needs it.
          node.succeed("nix-env -p /nix/var/nix/profiles/system --set $(readlink -f /run/current-system)")

      before = alpha.succeed("readlink /run/current-system").strip()

      suites = deployer.succeed("ls ${integrationTests}/bin/fleet_vm-*").split()
      assert len(suites) == 1, f"expected one fleet_vm test binary: {suites}"


      def step(name: str) -> None:
          with subtest(name):
              status, output = deployer.execute(
                  f"{suites[0]} --ignored --exact {name} --nocapture 2>&1",
                  timeout=dt.timedelta(minutes=40),
              )
              print(output)
              assert status == 0, f"{name} failed"
              # A renamed test would match nothing and still exit 0.
              assert "1 passed" in output, f"{name} did not run"


      step("fleet_lifecycle_step1_node_list")
      step("fleet_lifecycle_step2_status")

      step("fleet_lifecycle_step3_deploy")
      alpha.succeed("test -e /etc/fleet-vm-deployed")
      alpha.succeed("test -e /run/keys/web.env")
      assert alpha.succeed("readlink /run/current-system").strip() != before

      step("fleet_lifecycle_step4_deploy_to_a_node_that_is_down")
      step("fleet_lifecycle_step5_journal")

      step("fleet_lifecycle_step6_rollback")
      alpha.fail("test -e /etc/fleet-vm-deployed")
      assert alpha.succeed("readlink /run/current-system").strip() == before

      step("fleet_lifecycle_step7_review_on_the_node")
      beta.fail("test -e /etc/fleet-vm-deployed")

      step("fleet_lifecycle_step8_a_node_without_an_answer_goes_back")
      alpha.fail("test -e /etc/fleet-vm-deployed")
      assert alpha.succeed("readlink /run/current-system").strip() == before

      step("fleet_lifecycle_step9_a_healthy_node_keeps_the_new_system")
      alpha.succeed("test -e /etc/fleet-vm-deployed")
    '';
}
