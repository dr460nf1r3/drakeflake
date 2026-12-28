{
  pkgs,
  src,
  drakeflake,
  integrationTests,
}:
let
  guest = pkgs.callPackage ./guest.nix { inherit src drakeflake; };
  inherit (guest) testTools;

  # Alphabetical node order fixes the test-VLAN addresses, so renaming
  # either node breaks the fixtures keeping the target reachable.
  targetExtra = {
    services.openssh.enable = true;
    networking.firewall.allowedTCPPorts = [ 22 ];
  };
  runnerExtra = {
    environment.systemPackages = [ pkgs.openssh ];
  };

  testEnv =
    "HOME=/home/test XDG_CACHE_HOME=/tmp/vm-itest/cache XDG_CONFIG_HOME=/tmp/vm-itest/config"
    + " XDG_STATE_HOME=/tmp/vm-itest/state"
    + " DRAKEFLAKE_TEST_FLAKE=/tmp/vm-flake DRAKEFLAKE_TEST_HOST=testhost"
    + " DRAKEFLAKE_TEST_LIFECYCLE_FLAKE=/tmp/vm-lifecycle-flake"
    + " DRAKEFLAKE_TEST_LIFECYCLE_STATE=/tmp/vm-itest/lifecycle-state"
    + " DRAKEFLAKE_VM_GUEST=1"
    + " PATH=${pkgs.lib.makeBinPath testTools}:$PATH";

  # Pinned against the cleanup's garbage collection, which would
  # otherwise whiteout these shared host paths in the guest overlay.
  gcroots = [ integrationTests ] ++ testTools;
  gcrootsArg = pkgs.lib.concatMapStringsSep " " toString gcroots;

  # Long composed commands break the serial transport, so the target runs a script.
  runStep = pkgs.writeShellScript "run-step.sh" ''
    export ${testEnv}
    if [ "$1" = gcroot ]; then
      n=0
      for path in ${gcrootsArg}; do
        n=$((n + 1))
        sudo -n ln -sf "$path" "/nix/var/nix/gcroots/auto/drakeflake-suite-$n" || exit 1
      done
      exit 0
    fi
    if [ "$1" = detached ]; then
      rm -f /tmp/vm-itest/detached.log
      export DRAKEFLAKE_HELPER=${drakeflake}/libexec/drakeflake-helper
      setsid nohup "$0" "$2" > /tmp/vm-itest/detached.log 2>&1 < /dev/null &
      exit 0
    fi
    failed=0
    for test in ${integrationTests}/bin/*; do
      "$test" --ignored --test-threads=1 "$1" || failed=1
    done
    echo "STEP:$failed"
    exit "$failed"
  '';
in
pkgs.testers.runNixOSTest {
  name = "drakeflake-vm-lifecycle";

  nodes.runner = {
    imports = [
      guest.machineModule
      runnerExtra
    ];
  };

  nodes.target = {
    imports = [
      guest.machineModule
      targetExtra
      # Registered at boot for their references, which the symlinks below need.
      { virtualisation.additionalPaths = gcroots; }
    ];
  };

  testScript = ''
    import datetime

    runner.wait_for_unit("multi-user.target")
    target.wait_for_unit("multi-user.target")

    target_ip = target.succeed("ip -4 -brief addr show eth1 | head -n 1").split()[2].split("/")[0]
    print("target ip: " + target_ip)
    assert target_ip == "192.168.1.2", "unexpected target address: " + target_ip

    target.succeed("${guest.stageFixtures}")

    print(target.succeed("timeout 20 runuser -u test -- bash -c 'echo SU-OK && id'"))

    # A password prompt here would hang the suite instead of failing it.
    print(target.succeed("ls -la /run/wrappers/bin/"))
    _, pkexec_out = target.execute(
        "timeout 10 runuser -u test -- /run/wrappers/bin/pkexec true && echo PKEXEC:0 || echo PKEXEC:$?",
        timeout=datetime.timedelta(seconds=60),
    )
    print(pkexec_out)
    _, sudo_out = target.execute(
        "timeout 10 runuser -u test -- /run/wrappers/bin/sudo -n true && echo SUDO:0 || echo SUDO:$?",
        timeout=datetime.timedelta(seconds=60),
    )
    print(sudo_out)

    # Before any switch: afterwards only SSH reaches the target.
    runner.succeed("ssh-keygen -t ed25519 -N \"\" -f /tmp/ssh-key")
    pubkey = runner.succeed("cat /tmp/ssh-key.pub").strip()
    target.succeed(
        "mkdir -p /home/test/.ssh && chmod 700 /home/test/.ssh && echo \"" + pubkey + "\" > /home/test/.ssh/authorized_keys && chmod 600 /home/test/.ssh/authorized_keys && chown -R test:test /home/test/.ssh"
    )

    def on_target(command, timeout):
        return runner.execute(
            "ssh -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -o ConnectTimeout=10 -o BatchMode=yes -i /tmp/ssh-key test@" + target_ip + " " + command,
            timeout=timeout,
        )

    _, smoke_out = on_target("echo SSH-OK", datetime.timedelta(seconds=60))
    print(smoke_out)
    assert "SSH-OK" in smoke_out, "cannot reach the target over SSH: " + smoke_out

    target.succeed("cp ${runStep} /tmp/vm-itest/run-step.sh")

    def run_step(filter, timeout):
        status, out = on_target("/tmp/vm-itest/run-step.sh " + filter, timeout)
        print(out)
        return status

    def wait_for_target_ssh():
        for _wait in range(0, 20):
            status, _ = on_target("echo UP", datetime.timedelta(seconds=60))
            if status == 0:
                return
            runner.succeed("sleep 15", timeout=datetime.timedelta(seconds=60))
        raise Exception("the target never came back over SSH")

    # A dropped connection (255) only means the switch took the channel
    # down. The generations afterwards say whether the switch worked.
    def run_switch_step(filter):
        try:
            status, out = on_target(
                "/tmp/vm-itest/run-step.sh " + filter,
                datetime.timedelta(seconds=3000),
            )
        except Exception as err:
            print("switch step dropped: " + str(err))
            return 255
        print(out)
        return status

    print("step 1: first switch")
    assert run_switch_step("vm_lifecycle_step1_switch") in [0, 255]
    wait_for_target_ssh()

    print("step 2: compare and record")
    assert run_step("vm_lifecycle_step2_compare", datetime.timedelta(seconds=900)) == 0

    print("step 3: second switch")
    assert run_switch_step("vm_lifecycle_step3_second_switch") in [0, 255]
    wait_for_target_ssh()

    print("step 4: verify")
    assert run_step("vm_lifecycle_step4_verify", datetime.timedelta(seconds=300)) == 0

    print("step 5: rollback")
    assert run_switch_step("vm_lifecycle_step5_rollback") in [0, 255]
    wait_for_target_ssh()

    print("step 6: verify and compare")
    assert run_step("vm_lifecycle_step6_verify", datetime.timedelta(seconds=900)) == 0

    # Detached, because a switch may take the SSH channel down, and the timer then goes back.
    print("step 7: safety timer")
    on_target("/tmp/vm-itest/run-step.sh detached vm_lifecycle_step7_safety_timer", datetime.timedelta(seconds=60))
    for _wait in range(0, 200):
        runner.succeed("sleep 15", timeout=datetime.timedelta(seconds=60))
        _, log = on_target("cat /tmp/vm-itest/detached.log", datetime.timedelta(seconds=60))
        if "STEP:" in log:
            break
    print(log)
    assert "STEP:0" in log, "the safety timer step failed"
    wait_for_target_ssh()

    # Last: it must see the generations the lifecycle left.
    print("gcroot the suite tools")
    assert run_step("gcroot", datetime.timedelta(seconds=600)) == 0
    print("cleanup")
    assert run_step("vm_cleanup_keep_all", datetime.timedelta(seconds=2400)) == 0

    # The teardown syncs every machine it sees up, including the dead
    # target channel: power the target off host-side first.
    try:
        target.crash()
    except Exception as err:
        print("target crash: " + str(err))
  '';
}
