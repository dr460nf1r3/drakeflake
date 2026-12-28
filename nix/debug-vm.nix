{
  pkgs,
  src,
  drakeflake,
  integrationTests,
}:
let
  guest = pkgs.callPackage ./guest.nix { inherit src drakeflake; };
  inherit (guest) testTools;
in
guest.debugVm {
  name = "drakeflake-debug-vm";
  display = 1;
  module = {
    systemd.services.drakeflake-itest = {
      description = "DrakeFlake safe integration suite";
      after = [
        "debug-fixtures.service"
        "network-online.target"
      ];
      wants = [ "network-online.target" ];
      wantedBy = [ "multi-user.target" ];
      path = testTools ++ [ pkgs.util-linux ];
      serviceConfig = {
        Type = "oneshot";
        TimeoutStartSec = "3h";
        StandardOutput = "tty";
        TTYPath = "/dev/ttyS0";
      };
      script = ''
        say() { echo "DRAKEFLAKE $(date +%T) $*" > /dev/ttyS0; }
        say "suite start"
        online=OFFLINE
        curl -s -o /dev/null --max-time 10 https://api.github.com/zen && online=ONLINE
        say "network: $online"
        runuser -u test -- bash -c '
          export HOME=/home/test XDG_CACHE_HOME=/tmp/vm-itest/cache \
            XDG_CONFIG_HOME=/tmp/vm-itest/config XDG_STATE_HOME=/tmp/vm-itest/state \
            DRAKEFLAKE_TEST_FLAKE=/tmp/vm-flake DRAKEFLAKE_TEST_HOST=testhost \
            DRAKEFLAKE_TEST_HM_FLAKE=/tmp/vm-hm-flake DRAKEFLAKE_TEST_HM_HOST=hmhost \
            DRAKEFLAKE_TEST_LIFECYCLE_FLAKE=/tmp/vm-lifecycle-flake \
            DRAKEFLAKE_VM_GUEST=1 DRAKEFLAKE_LOCK_DIR=/tmp/vm-flake \
            PATH=${pkgs.lib.makeBinPath testTools}:$PATH
          cd /tmp
          for test in ${integrationTests}/bin/*; do
            "$test" --ignored --test-threads=2 --skip lifecycle --skip cleanup --skip every_answer_makes_a_system --skip enough_queries_show_something_useful --skip every_template_evaluates --skip vm_generations_compare > /tmp/vm-itest/safe-$(basename "$test").log 2>&1 || echo "FAILED $test" >> /tmp/vm-itest/failures
          done
        '
        say "safe tests done"
        say "failures: $({ wc -l < /tmp/vm-itest/failures; } 2>/dev/null || echo 0)"
        for log in /tmp/vm-itest/safe-*.log; do
          say "--- $log"
          tail -n 40 "$log" | sed 's/\x1b\[[0-9;]*m//g' > /dev/ttyS0
        done
        say "suite end"
        systemctl poweroff
      '';
    };
  };
}
