{
  pkgs,
  src,
  drakeflake,
  functionIndex,
  integrationTests,
}:
let
  guest = pkgs.callPackage ./guest.nix { inherit src drakeflake; };
  inherit (guest) fixture;

  # The script finds the fixtures next to itself.
  selftest = pkgs.runCommand "selftest-files" { } ''
    mkdir -p $out/tests/fixtures
    cp -r ${src}/scripts $out/
    cp -r ${src}/tests/fixtures/. $out/tests/fixtures
    chmod -R u+w $out
    rm -r $out/tests/fixtures/testflake
    cp -r ${fixture "testflake"} $out/tests/fixtures/testflake
  '';
in
pkgs.testers.runNixOSTest {
  name = "drakeflake-vm-selftest";

  nodes.machine = guest.machineModule;

  testScript = ''
    machine.wait_for_unit("multi-user.target")
    machine.succeed(
        "cp -r ${fixture "testflake"} /tmp/vm-flake"
        + " && cp -r ${fixture "hmflake"} /tmp/vm-hm-flake"
        + " && cp -r ${fixture "lifecycleflake"} /tmp/vm-lifecycle-flake"
        + " && chmod -R u+w /tmp/vm-flake /tmp/vm-hm-flake /tmp/vm-lifecycle-flake"
        + " && mkdir -p /tmp/vm-run /tmp/vm-itest/cache /tmp/vm-itest/config /tmp/vm-itest/state"
        + " && chown -R test /tmp/vm-flake /tmp/vm-hm-flake /tmp/vm-lifecycle-flake"
        + " /tmp/vm-itest /tmp/vm-run"
    )

    print(machine.succeed("timeout 20 runuser -u test -- bash -c 'echo SU-OK && id'"))

    # The pseudo-terminal test only runs online: rebuilding hello needs its build-time closure, which is not baked in.
    online = "ONLINE" in machine.succeed(
        "curl -s -o /dev/null --max-time 10 https://api.github.com/zen && echo ONLINE || echo OFFLINE"
    )
    offline_skips = (
        ""
        if online
        else " --skip vm_flake_update_copy --skip vm_lock_check_runs"
        + " --skip live_check_updates --skip live_home_manager"
    )
    nom_env = (
        " DRAKEFLAKE_NOM=${pkgs.nix-output-monitor}/bin/nom"
        + " DRAKEFLAKE_NOM_INSTALLABLE=/tmp/vm-flake#nixosConfigurations.testhost.pkgs.hello"
        if online
        else ""
    )

    status, _ = machine.execute(
        "runuser -u test -- bash -c '"
        + "{ export HOME=/home/test XDG_CACHE_HOME=/tmp/vm-itest/cache XDG_CONFIG_HOME=/tmp/vm-itest/config"
        + " XDG_STATE_HOME=/tmp/vm-itest/state"
        + " DRAKEFLAKE_TEST_FLAKE=/tmp/vm-flake DRAKEFLAKE_TEST_HOST=testhost"
        + " DRAKEFLAKE_TEST_HM_FLAKE=/tmp/vm-hm-flake DRAKEFLAKE_TEST_HM_HOST=hmhost"
        + " DRAKEFLAKE_TEST_LIFECYCLE_FLAKE=/tmp/vm-lifecycle-flake"
        + " DRAKEFLAKE_VM_GUEST=1 DRAKEFLAKE_LOCK_DIR=/tmp/vm-flake"
        + nom_env
        + " failed=0"
        + " && for test in ${integrationTests}/bin/*;"
        + " do \"$test\" --ignored --test-threads=2 --skip lifecycle --skip cleanup"
        + " --skip every_answer_makes_a_system --skip enough_queries_show_something_useful --skip every_template_evaluates --skip vm_generations_compare"
        + offline_skips
        + " || failed=1; done"
        + " ; echo \"$(date +%T) safe tests done, failures: $failed\"; exit $failed"
        + " ; } > /tmp/vm-itest/out.log 2>&1"
        + "'",
        timeout=7200,
    )
    print(machine.succeed("cat /tmp/vm-itest/out.log"))
    assert status == 0, "the integration suite failed"

    machine.execute(
        "runuser -u test -- bash -c '"
        + "export HOME=/home/test TMPDIR=/tmp SELFTEST_ROOT=/tmp/vm-run SELFTEST_APPLY=build SELFTEST_TIMEOUT=5400"
        + " SELFTEST_BINARY=${drakeflake}/bin/drakeflake"
        + " DRAKEFLAKE_FUNCTION_INDEX=${functionIndex}/functions.json"
        + (" SELFTEST_OFFLINE=1" if not online else "")
        + " && bash ${selftest}/scripts/selftest.sh plain > /tmp/vm-run/result.log 2>&1"
        + "'",
        timeout=5500,
    )

    print(machine.succeed("cat /tmp/vm-run/result.log"))
    print(machine.succeed("grep -a -m10 'SELFTEST FAIL' /tmp/vm-run/plain/out.log || true"))
    print(machine.succeed("grep -a -m2 -A40 'derivations will be built' /tmp/vm-run/plain/out.log || true"))
    print(machine.succeed("grep -a -m10 'unable to download' /tmp/vm-run/plain/out.log || true"))
    print(machine.succeed("cat /tmp/vm-run/plain/flake/drakeflake.nix 2>/dev/null || true"))
    print(machine.succeed("tail -c 20000 /tmp/vm-run/plain/out.log"))
    machine.succeed("grep -q 'SELFTEST PASS' /tmp/vm-run/result.log")
  '';
}
